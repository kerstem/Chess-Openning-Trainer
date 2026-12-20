<script lang="ts">
    import { onMount, onDestroy } from 'svelte';
    import { Chessground } from 'chessground';
    import type { Api } from 'chessground/api';
    import type { Dests } from 'chessground/types';
    import { Chess, type Square } from 'chess.js';
    import 'chessground/assets/chessground.base.css';
    import 'chessground/assets/chessground.brown.css'; // опционально, но лучше добавить
    import 'chessground/assets/chessground.cburnett.css';
    import { START_FEN } from '$lib/chess';

    interface Props {
        fen?: string;
        orientation?: 'white' | 'black';
        interactive?: boolean;
        onMove?: (move: { from: string; to: string; promotion?: string }) => void;
    }

    let {
        fen = START_FEN,
        orientation = 'white',
        interactive = true,
        onMove,
    }: Props = $props();

    let el: HTMLDivElement;
    let ground = $state<Api | null>(null);

    function computeDests(fenStr: string): Dests {
        const dests: Dests = new Map();
        try {
            const chess = new Chess(fenStr);
            for (const m of chess.moves({ verbose: true })) {
                const arr = dests.get(m.from) ?? [];
                arr.push(m.to);
                dests.set(m.from, arr);
            }
        } catch {
            // битый fen — пустые dests
        }
        return dests;
    }

    function turnColor(fenStr: string): 'white' | 'black' {
        return fenStr.split(' ')[1] === 'b' ? 'black' : 'white';
    }

    onMount(() => {
        ground = Chessground(el, {
            fen,
            orientation,
            coordinates: true,
            animation: { enabled: true, duration: 200 },
            highlight: { lastMove: true, check: true },
            movable: {
                free: false,
                color: 'both',
                dests: computeDests(fen),
                events: {
                    after: (orig, dest) => {
                        // Определяем превращение сами: пешка на последнюю горизонталь
                        let promotion: string | undefined;
                        try {
                            const chess = new Chess(fen); // позиция ДО хода
                            const piece = chess.get(orig as Square);
                            if (piece?.type === 'p' && (dest[1] === '8' || dest[1] === '1')) {
                                promotion = 'q'; // по умолчанию в ферзя
                            }
                        } catch {
                            // игнорируем
                        }
                        onMove?.({ from: orig, to: dest, promotion });
                    },
                },
            },
        });
    });

    $effect(() => {
        const g = ground;
        const f = fen;
        if (!g) return;
        g.set({
            fen: f,
            turnColor: turnColor(f),
            movable: { dests: computeDests(f) },
        });
    });

    $effect(() => {
        const g = ground;
        const o = orientation;
        if (!g) return;
        g.set({ orientation: o });
    });

    onDestroy(() => {
        ground?.destroy();
    });

    export function setPosition(newFen: string) {
        // позиция обновляется реактивно через prop fen
    }

    export function setOrientation(newOrientation: 'white' | 'black') {
        ground?.set({ orientation: newOrientation });
    }
</script>

<div bind:this={el} class="cg-host"></div>

<style>
    .cg-host {
        width: 100%;
        height: 100%;
    }

    .cg-host :global(.cg-wrap) {
        width: 100%;
        height: 100%;
    }
</style>