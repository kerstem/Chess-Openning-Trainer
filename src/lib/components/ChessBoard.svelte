<script lang="ts">
    import { onMount, onDestroy } from 'svelte';
    import { Chessboard, COLOR } from 'cm-chessboard';
    import 'cm-chessboard/assets/chessboard.css';
    import { START_FEN } from '$lib/chess';

    interface Props {
        fen?: string;
        orientation?: 'white' | 'black';
        size?: number;
        interactive?: boolean;
        onMove?: (move: { from: string; to: string; promotion?: string }) => void;
    }

    let {
        fen = START_FEN,
        orientation = 'white',
        size = 520,
        interactive = true,
        onMove,
    }: Props = $props();

    let boardElement: HTMLDivElement;
    let chessboard = $state<Chessboard | null>(null);

    // 'white' -> 'w', 'black' -> 'b' (внутренние коды cm-chessboard)
    function colorCode(o: 'white' | 'black'): string {
        return o === 'white' ? COLOR.white : COLOR.black;
    }

    async function loadPieceSprite() {
        if (document.getElementById('chess-piece-sprite')) return;
        try {
            const response = await fetch('/cm-chessboard/assets/pieces/standard.svg');
            if (!response.ok) return;
            const svgText = await response.text();
            const div = document.createElement('div');
            div.id = 'chess-piece-sprite';
            div.style.display = 'none';
            div.innerHTML = svgText;
            document.body.appendChild(div);
        } catch (error) {
            console.error('Ошибка загрузки спрайта:', error);
        }
    }

    onMount(async () => {
        await loadPieceSprite();

        chessboard = new Chessboard(boardElement, {
            position: fen,
            orientation: colorCode(orientation),   // ← вот тут 'w' или 'b'
            style: {
                cssClass: 'default',
                showCoordinates: true,
            },
        });

        if (interactive) {
            chessboard.enableMoveInput((event: any) => {
                if (event.type === 'moveInputFinished') {
                    const from = event.moveFromSquare ?? event.squareFrom;
                    const to = event.moveToSquare ?? event.squareTo;
                    const promotion = event.promotion ?? undefined;

                    if (from && to && onMove) {
                        onMove({ from, to, promotion });
                    }
                }
                return true;
            });
        }
    });

    $effect(() => {
        const board = chessboard;
        const currentFen = fen;
        if (!board) return;
        board.setPosition(currentFen).catch(() => {});
    });

    $effect(() => {
        const board = chessboard;
        const orient = colorCode(orientation);   // ← 'w' или 'b'
        if (!board) return;
        board.setOrientation(orient, false).catch(() => {});
    });

    onDestroy(() => {
        if (chessboard) {
            chessboard.destroy();
        }
    });

    export function setPosition(newFen: string) {
        if (chessboard) {
            chessboard.setPosition(newFen).catch(() => {});
        }
    }

    export function setOrientation(newOrientation: 'white' | 'black') {
        if (chessboard) {
            chessboard.setOrientation(colorCode(newOrientation), false).catch(() => {});
        }
    }
</script>

<div bind:this={boardElement} class="chessboard" style="width: {size}px; height: {size}px;"></div>

<style>
    .chessboard {
        max-width: 100%;
    }
</style>