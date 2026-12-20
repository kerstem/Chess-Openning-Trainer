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

    function getMoveIcon(node: NodeTree): string {
        if (node.is_player_move) return '👤';
        return '🤖';
    }

    function getAnnotationBadges(node: NodeTree): string[] {
        const badges: string[] = [];
        if (node.is_common_mistake) badges.push('❌ Ошибка');
        if (node.is_trap) badges.push('🪤 Ловушка');
        if (node.is_bookmark) badges.push('📌 Закладка');
        return badges;
    }
</script>

<div class="repertoire-tree">
    {#each tree as node, i (node.id)}
        <div class="tree-branch">
            <div 
                class="tree-node {selectedNodeId === node.id ? 'selected' : ''}"
                onclick={() => handleClick(node)}
                role="button"
                tabindex="0"
                onkeydown={(e) => e.key === 'Enter' && handleClick(node)}
            >
                <div class="node-content">
                    <span class="move-icon">{getMoveIcon(node)}</span>
                    <span class="move-number">{Math.floor(node.depth / 2) + 1}{node.depth % 2 === 0 ? '.' : '...'}</span>
                    <span class="move-san">{node.move_san}</span>
                    
                    {#each getAnnotationBadges(node) as badge}
                        <span class="badge">{badge}</span>
                    {/each}
                </div>
                
                <button 
                    class="delete-btn"
                    onclick={(e) => handleDelete(e, node)}
                    title="Удалить ветку"
                >
                    🗑
                </button>
            </div>
            
            {#if node.children.length > 0}
                <div class="children">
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
    .repertoire-tree {
        font-family: 'Courier New', monospace;
        user-select: none;
    }

    .tree-branch {
        margin-left: 0;
    }

    .children {
        margin-left: 20px;
        border-left: 1px solid #333;
        padding-left: 12px;
    }

    .tree-node {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 8px 12px;
        margin: 2px 0;
        border-radius: 6px;
        cursor: pointer;
        background: #1a1a2e;
        transition: all 0.2s;
    }

    .tree-node:hover {
        background: #16213e;
    }

    .tree-node.selected {
        background: #0f3460;
        border-left: 3px solid #4fc3f7;
    }

    .node-content {
        display: flex;
        align-items: center;
        gap: 8px;
        flex: 1;
    }

    .move-icon {
        font-size: 14px;
    }

    .move-number {
        color: #888;
        font-size: 12px;
        min-width: 30px;
    }

    .move-san {
        font-weight: bold;
        color: #eee;
        font-size: 14px;
    }

    .badge {
        font-size: 10px;
        padding: 2px 6px;
        background: #333;
        border-radius: 4px;
        color: #aaa;
    }

    .delete-btn {
        background: transparent;
        border: none;
        cursor: pointer;
        opacity: 0.3;
        font-size: 14px;
        padding: 4px;
        transition: opacity 0.2s;
    }

    .delete-btn:hover {
        opacity: 1;
    }

    .tree-node:hover .delete-btn {
        opacity: 0.7;
    }
</style>