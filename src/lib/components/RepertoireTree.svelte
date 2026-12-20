<script lang="ts">
  import { tick } from 'svelte';
  import type { NodeTree } from '$lib/api/tauri';

  interface Props {
    tree: NodeTree[];
    selectedNodeId?: number;
    onSelect?: (node: NodeTree) => void;
    onDelete?: (node: NodeTree) => void;
  }

  let { tree, selectedNodeId, onSelect, onDelete }: Props = $props();

  let collapsed = $state<Record<number, boolean>>({});
  let treeEl = $state<HTMLDivElement | undefined>(undefined);

  function findPath(nodes: NodeTree[], targetId: number | undefined): number[] {
    if (targetId === undefined) return [];
    for (const n of nodes) {
      if (n.id === targetId) return [n.id];
      const sub = findPath(n.children ?? [], targetId);
      if (sub.length) return [n.id, ...sub];
    }
    return [];
  }

  let selectedPath = $derived(findPath(tree, selectedNodeId));
  let selectedAncestors = $derived(new Set(selectedPath.slice(0, -1)));

  interface LineNode {
    node: NodeTree;
    depth: number;
  }

  interface Line {
    level: number;
    nodes: LineNode[];
    branchNodeId?: number;
    collapsedBranch?: boolean;
  }

  function buildLines(
    roots: NodeTree[],
    selectedAncestors: Set<number>,
    collapsed: Record<number, boolean>
  ): Line[] {
    const lines: Line[] = [];

    function walk(node: NodeTree, depth: number, level: number) {
      const lineNodes: LineNode[] = [];
      let cur: NodeTree = node;
      let curDepth = depth;
      let branchId: number | undefined;
      let isCollapsedBranch = false;

      while (true) {
        lineNodes.push({ node: cur, depth: curDepth });
        const children = cur.children ?? [];

        if (children.length === 0) break;

        const isCollapsed =
          !!collapsed[cur.id] && !selectedAncestors.has(cur.id);

        if (children.length > 1) {
          branchId = cur.id;
          isCollapsedBranch = isCollapsed;
          break;
        }

        if (isCollapsed) break;
        cur = children[0];
        curDepth++;
      }

      lines.push({
        level,
        nodes: lineNodes,
        branchNodeId: branchId,
        collapsedBranch: isCollapsedBranch,
      });

      if (branchId !== undefined && !isCollapsedBranch) {
        const branchChildren = cur.children ?? [];
        for (const child of branchChildren) {
          walk(child, curDepth + 1, level + 1);
        }
      }
    }

    for (const root of roots) {
      walk(root, 0, 0);
    }

    return lines;
  }

  let lines = $derived(buildLines(tree, selectedAncestors, collapsed));

  function toggleCollapse(nodeId: number) {
    if (selectedAncestors.has(nodeId)) return;
    collapsed = { ...collapsed, [nodeId]: !collapsed[nodeId] };
  }

  function moveLabel(depth: number): string {
    const num = Math.floor(depth / 2) + 1;
    return depth % 2 === 0 ? `${num}.` : `${num}...`;
  }

  function findScrollContainer(el: HTMLElement): HTMLElement | null {
    const known = el.closest('.tree-container') as HTMLElement | null;
    if (known) return known;

    let p = el.parentElement;
    while (p) {
      const s = getComputedStyle(p);
      if (
        /(auto|scroll)/.test(s.overflowY) ||
        /(auto|scroll)/.test(s.overflowX)
      ) {
        return p;
      }
      p = p.parentElement;
    }
    return null;
  }

  function ensureSelectedVisible(
    el: HTMLElement,
    id: number,
    behavior: ScrollBehavior = 'auto'
  ) {
    const container = findScrollContainer(el);
    if (!container) return;

    const target = el.querySelector<HTMLElement>(`[data-node-id="${id}"]`);
    if (!target) return;

    const cRect = container.getBoundingClientRect();
    const rRect = target.getBoundingClientRect();
    const pad = 16;

    let top = container.scrollTop;
    let left = container.scrollLeft;
    let changed = false;

    if (rRect.top < cRect.top + pad) {
      top += rRect.top - (cRect.top + pad);
      changed = true;
    } else if (rRect.bottom > cRect.bottom - pad) {
      top += rRect.bottom - (cRect.bottom - pad);
      changed = true;
    }

    if (rRect.right > cRect.right - pad) {
      left += rRect.right - (cRect.right - pad);
      changed = true;
    } else if (rRect.left < cRect.left + pad) {
      left += rRect.left - (cRect.left + pad);
      changed = true;
    }

    if (changed) {
      container.scrollTo({
        top: Math.max(0, top),
        left: Math.max(0, left),
        behavior,
      });
    }
  }

  $effect(() => {
    const id = selectedNodeId;
    const _lines = lines;
    const el = treeEl;

    if (id === undefined || !el) return;

    let cancelled = false;

    tick().then(() => {
      if (cancelled) return;
      requestAnimationFrame(() => {
        if (cancelled) return;
        ensureSelectedVisible(el, id, 'auto');
      });
    });

    return () => {
      cancelled = true;
    };
  });

  $effect(() => {
    const el = treeEl;
    if (!el) return;

    const container = findScrollContainer(el);
    if (!container) return;

    const ro = new ResizeObserver(() => {
      const id = selectedNodeId;
      if (id !== undefined) {
        ensureSelectedVisible(el, id, 'auto');
      }
    });
    ro.observe(container);

    return () => ro.disconnect();
  });
</script>

<div class="tree" bind:this={treeEl}>
  {#each lines as line, li (li)}
    <div class="tree-line">
      {#each Array(line.level) as _, g}
        <span class="guide-col" aria-hidden="true"></span>
      {/each}

      {#if line.branchNodeId !== undefined}
        <button
          type="button"
          class={['branch-toggle', line.collapsedBranch && 'collapsed']}
          disabled={selectedAncestors.has(line.branchNodeId)}
          onclick={(e) => {
            e.stopPropagation();
            toggleCollapse(line.branchNodeId!);
          }}
          title={selectedAncestors.has(line.branchNodeId)
            ? 'Ветка содержит текущий ход'
            : line.collapsedBranch
              ? 'Развернуть ветку'
              : 'Свернуть ветку'}
        >
          {line.collapsedBranch ? '+' : '−'}
        </button>
      {:else}
        <span class="branch-spacer" aria-hidden="true"></span>
      {/if}

      <div class="line-moves">
        {#each line.nodes as item (item.node.id)}
          <span
            class={[
              'move',
              item.node.id === selectedNodeId && 'selected',
              item.node.is_player_move ? 'ours' : 'theirs',
            ]}
            data-node-id={item.node.id}
            role="button"
            tabindex="0"
            onclick={() => onSelect?.(item.node)}
            onkeydown={(e) => {
              if (e.target !== e.currentTarget) return;
              if (e.key === 'Enter' || e.key === ' ') {
                e.preventDefault();
                onSelect?.(item.node);
              }
            }}
          >
            <span class="move-number">{moveLabel(item.depth)}</span>
            <span class="move-san">
              {item.node.move_san || item.node.move_uci}
            </span>
            {#if item.node.id === selectedNodeId && onDelete}
              <button
                type="button"
                class="delete-btn"
                onclick={(e) => {
                  e.stopPropagation();
                  onDelete?.(item.node);
                }}
                title="Удалить узел"
              >
                ×
              </button>
            {/if}
          </span>
        {/each}
      </div>
    </div>
  {/each}
</div>

<style>
  .tree {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    width: max-content;
    min-width: 100%;
    padding: 4px 10px 10px 2px;
  }

  .tree-line {
    display: flex;
    align-items: stretch;
    white-space: nowrap;
    min-width: 100%;
    box-sizing: border-box;
  }

  .guide-col {
    width: 16px;
    flex: 0 0 16px;
    border-left: 1px solid #2a2a3e;
    box-sizing: border-box;
  }

  .branch-toggle,
  .branch-spacer {
    width: 14px;
    height: 14px;
    flex: 0 0 14px;
    align-self: center;
    margin: 0 6px 0 2px;
  }

  .branch-toggle {
    padding: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 50%;
    border: 1px solid #6c7085;
    background: #1a1a2e;
    color: #9aa0b5;
    font-size: 12px;
    line-height: 1;
    cursor: pointer;
    transition: border-color 0.12s, color 0.12s, background 0.12s;
  }

  .branch-toggle:hover:not(:disabled) {
    border-color: #3d7eff;
    color: #cfd8ff;
    background: #20203a;
  }

  .branch-toggle:disabled {
    cursor: default;
    opacity: 0.5;
  }

  .branch-toggle.collapsed {
    color: #cfd8ff;
    border-color: #3d7eff;
  }

  .line-moves {
    display: flex;
    align-items: center;
    flex-wrap: nowrap;
    padding: 2px 0;
    min-width: 0;
  }

  .move {
    display: inline-flex;
    align-items: baseline;
    gap: 4px;
    padding: 1px 3px;
    margin-right: 4px;
    border-radius: 3px;
    border: 1px solid transparent;
    cursor: pointer;
    color: #9aa0b5;
    font-size: 13px;
    line-height: 1.45;
    outline: none;
    white-space: nowrap;
    background: transparent;
    transition: background 0.1s, border-color 0.1s;
  }

  .move:hover {
    background: #20203a;
  }

  .move:focus-visible {
    border-color: #2d5f9e;
  }

  .move.selected {
    background: #17345c;
    border-color: #2d5f9e;
    color: #e6eeff;
  }

  .move.ours .move-san {
    color: #cfd8ff;
    font-weight: 600;
  }

  .move.theirs .move-san {
    color: #9aa0b5;
    font-weight: 400;
  }

  .move.selected .move-san {
    color: #ffffff;
  }

  .move-number {
    flex-shrink: 0;
    color: #6c7085;
    font-variant-numeric: tabular-nums;
  }

  .move.selected .move-number {
    color: #9bb7ff;
  }

  .move-san {
    white-space: nowrap;
  }

  .delete-btn {
    margin-left: 2px;
    width: 14px;
    height: 14px;
    padding: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    border-radius: 3px;
    color: #8a8aa0;
    cursor: pointer;
    font-size: 13px;
    line-height: 1;
  }

  .delete-btn:hover {
    background: #3a1f2a;
    color: #ff8a9a;
  }
</style>