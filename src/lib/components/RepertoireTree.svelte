<!-- src/lib/components/RepertoireTree.svelte -->

<script lang="ts">
    import type { NodeTree } from '$lib/api/tauri';
    import RepertoireTree from './RepertoireTree.svelte';

    interface Props {
        tree: NodeTree[];
        selectedNodeId?: number;
        onSelect?: (node: NodeTree) => void;
        onDelete?: (node: NodeTree) => void;
    }

    let { tree, selectedNodeId, onSelect, onDelete }: Props = $props();

    function handleClick(node: NodeTree) {
        if (onSelect) onSelect(node);
    }

    function handleDelete(e: MouseEvent, node: NodeTree) {
        e.stopPropagation();
        if (confirm(`Удалить ход ${node.move_san} и всю ветку?`)) {
            if (onDelete) onDelete(node);
        }
    }
</script>

<div class="rep-tree">
    {#each tree as node (node.id)}
        <div class="branch">
            <div
                class="node {selectedNodeId === node.id ? 'sel' : ''}"
                onclick={() => handleClick(node)}
                onkeydown={(e) => e.key === 'Enter' && handleClick(node)}
                role="button"
                tabindex="0"
                title={node.comment ?? ''}
            >
                <span class="num">{Math.floor(node.depth / 2) + 1}{node.depth % 2 === 0 ? '.' : '…'}</span>
                <span class="san {node.is_player_move ? 'mine' : 'opp'}">{node.move_san}</span>

                {#if node.is_common_mistake}<span class="dot" title="Частая ошибка">❌</span>{/if}
                {#if node.is_trap}<span class="dot" title="Ловушка">🪤</span>{/if}
                {#if node.is_bookmark}<span class="dot" title="Закладка">📌</span>{/if}
                {#if node.comment}<span class="dot" title="Комментарий">💬</span>{/if}

                <button class="del" onclick={(e) => handleDelete(e, node)} title="Удалить ветку">✕</button>
            </div>

            {#if node.children.length > 0}
                <div class="kids">
                    <RepertoireTree
                        tree={node.children}
                        {selectedNodeId}
                        {onSelect}
                        {onDelete}
                    />
                </div>
            {/if}
        </div>
    {/each}
</div>

<style>
    .rep-tree {
        font-family: 'Courier New', monospace;
        user-select: none;
        font-size: 12px;
    }

    .node {
        display: flex;
        align-items: center;
        gap: 6px;
        padding: 2px 6px;
        margin: 1px 0;
        border-radius: 4px;
        cursor: pointer;
        line-height: 18px;
    }

    .node:hover {
        background: #16213e;
    }

    .node.sel {
        background: #0f3460;
        outline: 1px solid #4fc3f7;
    }

    .num {
        color: #666;
        min-width: 26px;
        font-size: 11px;
    }

    .san {
        font-weight: 600;
    }

    .san.mine {
        color: #eee;        /* наши ходы — яркие */
    }

    .san.opp {
        color: #8899aa;     /* ходы соперника — приглушённые */
    }

    .dot {
        font-size: 10px;
    }

    .del {
        margin-left: auto;
        background: transparent;
        border: none;
        color: #888;
        cursor: pointer;
        font-size: 11px;
        padding: 0 4px;
        opacity: 0;
    }

    .node:hover .del {
        opacity: 0.7;
    }

    .del:hover {
        opacity: 1 !important;
        color: #e94560;
    }

    .kids {
        margin-left: 10px;
        border-left: 1px solid #2a2a3e;
        padding-left: 6px;
    }
</style>