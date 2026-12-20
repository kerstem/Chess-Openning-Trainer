<script lang="ts">
  import { tick } from 'svelte';
  import { Chessground } from 'svelte5-chessground';
  import 'svelte5-chessground/style.css';
  import type { Api } from 'chessground/api';
  import type { Dests } from 'chessground/types';
  import { Chess, type Square } from 'chess.js';
  import { START_FEN } from '$lib/chess';

  interface Props {
    fen?: string;
    orientation?: 'white' | 'black';
    interactive?: boolean;
    onMove?: (move: {
      from: string;
      to: string;
      promotion?: string;
    }) => void | boolean | Promise<void | boolean>;
  }

  let {
    fen = START_FEN,
    orientation = 'white',
    interactive = true,
    onMove,
  }: Props = $props();

  let api = $state.raw<Api | undefined>(undefined);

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

  let dests = $derived(interactive ? computeDests(fen) : (new Map() as Dests));
  let turn = $derived(turnColor(fen));

  async function handleMove(from: string, to: string) {
    let promotion: string | undefined;

    try {
      const chess = new Chess(fen); // позиция ДО хода
      const piece = chess.get(from as Square);
      if (piece?.type === 'p' && (to[1] === '8' || to[1] === '1')) {
        promotion = 'q';
      }
    } catch {
      // игнорируем
    }

    const beforeFen = fen;

    // Ждём, пока родитель обработает ход (в Editor это async-сохранение)
    const result = await onMove?.({ from, to, promotion });

    // Даём Svelte обновить проп fen, если родитель его поменял
    await tick();

    // Если ход отклонён или fen не изменился — возвращаем фигуру назад
    if (result === false || fen === beforeFen) {
      api?.set({ fen: beforeFen });
    }
  }
</script>

<Chessground
  {fen}
  {orientation}
  bind:api
  coordinates={true}
  animationEnabled={true}
  animationDuration={180}
  highlightLastMove={true}
  highlightCheck={true}
  movableFree={false}
  movableColor={interactive ? 'both' : undefined}
  movableDests={dests}
  turnColor={turn}
  onMove={handleMove}
  fit="width"
/>

<style>
  :global(.cg-wrap cg-board) {
  background-color: #f0d9b5 !important;
  background-image: conic-gradient(
    #b58863 25%,
    transparent 0 50%,
    #b58863 0 75%,
    transparent 0
  ) !important;
  background-size: 25% 25% !important;
}
</style>