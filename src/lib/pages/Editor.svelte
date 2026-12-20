<!-- src/lib/pages/Editor.svelte -->

<script lang="ts">
    import { onMount } from 'svelte';
    import ChessBoard from '$lib/components/ChessBoard.svelte';
    import RepertoireTree from '$lib/components/RepertoireTree.svelte';
    import { currentRepertoire } from '$lib/stores/app';
    import { getRepertoireTree, addMove, deleteNode } from '$lib/api/tauri';
    import type { NodeTree, Repertoire } from '$lib/api/tauri';
    import { START_FEN } from '$lib/chess';

    let repertoire = $state<Repertoire | null>(null);
    let tree = $state<NodeTree[]>([]);
    let selectedNode = $state<NodeTree | null>(null);
    let currentFen = $state(START_FEN);
    let boardOrientation = $state<'white' | 'black'>('white');
    let boardSize = $state(560);

    let chessBoard: ChessBoard;

    onMount(async () => {
        if ($currentRepertoire) {
            repertoire = $currentRepertoire;
            // Ориентация по цвету репертуара
            boardOrientation = repertoire.color === 'black' ? 'black' : 'white';
            await loadTree();
        }
    });

    // Перевернуть доску вручную
    function flipBoard() {
        boardOrientation = boardOrientation === 'white' ? 'black' : 'white';
        console.log('flipBoard →', boardOrientation);
    }

    // Изменение размера
    function changeSize(delta: number) {
        boardSize = Math.min(800, Math.max(320, boardSize + delta));
    }

    async function loadTree() {
        if (!repertoire) return;
        tree = await getRepertoireTree(repertoire.id);
    }

    function handleSelectNode(node: NodeTree) {
        selectedNode = node;
        currentFen = node.fen;
        chessBoard?.setPosition(node.fen);
    }

    async function handleAddMove(move: { from: string; to: string; promotion?: string }) {
        if (!repertoire) return;

        const moveUci = move.from + move.to + (move.promotion || '');
        const parentId = selectedNode?.id ?? undefined;
        const isPlayerMove = selectedNode ? !selectedNode.is_player_move : true;

        try {
            // Проверяем есть ли уже такой ход среди дочерних узлов
            if (selectedNode) {
                const existingChild = selectedNode.children.find(
                    child => child.move_uci === moveUci
                );
                
                if (existingChild) {
                    handleSelectNode(existingChild);
                    return;
                }
            }

            const newNode = await addMove({
                repertoireId: repertoire.id,
                parentId,
                moveUci,
                isPlayerMove,
            });

            await loadTree();

            setTimeout(() => {
                const findNode = (nodes: NodeTree[]): NodeTree | null => {
                    for (const n of nodes) {
                        if (n.id === newNode.id) return n;
                        const found = findNode(n.children);
                        if (found) return found;
                    }
                    return null;
                };
                const found = findNode(tree);
                if (found) handleSelectNode(found);
            }, 100);
        } catch (error) {
            console.error('Ошибка добавления хода:', error);
            alert(`Невозможно добавить ход: ${error}`);
        }
    }

    async function handleDeleteNode(node: NodeTree) {
        try {
            await deleteNode(node.id);
            await loadTree();
            
            if (selectedNode?.id === node.id) {
                selectedNode = null;
                currentFen = START_FEN;
                chessBoard?.setPosition('start');
            }
        } catch (error) {
            console.error('Ошибка удаления:', error);
        }
    }

    function handleBackToStart() {
        selectedNode = null;
        currentFen = START_FEN;          // было: 'start'
        chessBoard?.setPosition(START_FEN);
    }

    function getOrientation(): 'white' | 'black' {
        return repertoire?.color === 'black' ? 'black' : 'white';
    }
</script>

<div class="editor">
    <div class="editor-header">
        <h2>Редактор репертуара</h2>
        {#if repertoire}
            <div class="repertoire-info">
                {repertoire.name} · {repertoire.color === 'white' ? '⬜ Белые' : '⬛ Чёрные'}
            </div>
        {/if}
    </div>

    <div class="editor-content">
        <div class="tree-panel">
            <div class="panel-header">
                <h3>Дерево ходов</h3>
                <button onclick={handleBackToStart} class="btn-small">
                    🏠 Начало
                </button>
            </div>
            <div class="tree-container">
                {#if tree.length > 0}
                    <RepertoireTree 
                        {tree} 
                        selectedNodeId={selectedNode?.id}
                        onSelect={handleSelectNode}
                        onDelete={handleDeleteNode}
                    />
                {:else}
                    <p class="empty">Дерево пустое. Сделай первый ход на доске!</p>
                {/if}
            </div>
        </div>

        <div class="board-panel">
            <div class="board-controls">
                <button onclick={flipBoard} class="btn-small">
                    ⟳ Перевернуть
                </button>
            </div>

            <div class="board-resizer">
                <ChessBoard 
                    bind:this={chessBoard}
                    fen={currentFen}
                    orientation={boardOrientation}
                    interactive={true}
                    onMove={handleAddMove}
                />
            </div>
            
            <div class="move-info">
                {#if selectedNode}
                    <p>
                        <strong>Последний ход:</strong> {selectedNode.move_san} 
                        ({selectedNode.is_player_move ? 'наш' : 'соперника'})
                    </p>
                    {#if selectedNode.comment}
                        <p class="comment">💬 {selectedNode.comment}</p>
                    {/if}
                {:else}
                    <p>Начальная позиция. Перетащи фигуру чтобы сделать ход.</p>
                {/if}
            </div>
        </div>
    </div>
</div>

<style>
    .editor {
        height: 100%;
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }

    .editor-header {
        padding: 16px 20px;
        border-bottom: 1px solid #2a2a3e;
        flex-shrink: 0;
    }

    h2 {
        color: #e0e0e0;
        margin: 0 0 8px 0;
    }

    .repertoire-info {
        color: #888;
        font-size: 14px;
    }

    .editor-content {
        flex: 1;
        display: flex;
        gap: 20px;
        padding: 20px;
        min-height: 0;
        overflow: hidden;
    }

    .tree-panel {
        width: 320px;
        flex-shrink: 0;
        background: #1a1a2e;
        border-radius: 12px;
        padding: 16px;
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }

    .panel-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        margin-bottom: 12px;
        flex-shrink: 0;
    }

    .panel-header h3 {
        margin: 0;
        color: #e0e0e0;
        font-size: 16px;
    }

    .btn-small {
        padding: 6px 12px;
        background: #0f3460;
        color: #fff;
        border: none;
        border-radius: 6px;
        cursor: pointer;
        font-size: 12px;
    }

    .tree-container {
        flex: 1;
        overflow-y: auto;
        overflow-x: hidden;
        padding-right: 8px;
        min-height: 0;
    }

    .empty {
        color: #666;
        text-align: center;
        font-style: italic;
        margin-top: 40px;
    }

    .board-panel {
        flex: 1;
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: 20px;
        min-width: 0;
        overflow: auto;
    }

    .board-controls {
        display: flex;
        gap: 12px;
        flex-wrap: wrap;
    }

    .board-resizer {
        resize: horizontal;      /* тянем только в сторону */
        overflow: hidden;        /* обязательно для resize */
        aspect-ratio: 1 / 1;     /* высота всегда = ширине */
        width: 520px;
        min-width: 320px;
        max-width: 75vh;         /* не выше окна */
        border: 2px solid #2a2a3e;
        border-radius: 8px;
    }

    .move-info {
        padding: 16px;
        background: #1a1a2e;
        border-radius: 8px;
        max-width: 600px;
        width: 100%;
    }

    .move-info p {
        margin: 8px 0;
        color: #ccc;
    }

    .comment {
        font-style: italic;
        color: #aaa !important;
    }

    /* Кастомный стиль для scrollbar */
    .tree-container::-webkit-scrollbar {
        width: 8px;
    }

    .tree-container::-webkit-scrollbar-track {
        background: #0f0f1e;
        border-radius: 4px;
    }

    .tree-container::-webkit-scrollbar-thumb {
        background: #2a2a3e;
        border-radius: 4px;
    }

    .tree-container::-webkit-scrollbar-thumb:hover {
        background: #3a3a4e;
    }
</style>