<script lang="ts">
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
    onMove?: (move: { from: string; to: string; promotion?: string }) => void;
  }

  let {
    fen = START_FEN,
    orientation = 'white',
    interactive = true,
    onMove,
  }: Props = $props();

  // API-ссылка: по документации храним в $state.raw и не пересоздаём[reference:2]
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

  // Реактивные производные: новый Map при каждом изменении fen[reference:3]
  let dests = $derived(interactive ? computeDests(fen) : new Map());
  let turn = $derived(turnColor(fen));

  function handleMove(from: string, to: string) {
    // Определяем превращение сами: пешка на последнюю горизонталь
    let promotion: string | undefined;
    try {
      const chess = new Chess(fen); // позиция ДО хода
      const piece = chess.get(from as Square);
      if (piece?.type === 'p' && (to[1] === '8' || to[1] === '1')) {
        promotion = 'q'; // по умолчанию в ферзя
      }
    } catch {
      // игнорируем
    }

    onMove?.({ from, to, promotion });

    // Если родитель отклонил ход и не обновил fen — откатываем доску
    // setTimeout даёт Svelte время обновить проп fen, если родитель его принял
    setTimeout(() => {
      if (api) {
        // api.set с текущим (возможно, уже обновлённым) fen
        api.set({ fen });
      }
    }, 0);
  }
</script>

<Chessground
  {fen}
  {orientation}
  bind:api
  coordinates={true}
  animationEnabled={true}
  animationDuration={200}
  highlightLastMove={true}
  highlightCheck={true}
  movableFree={false}
  movableColor={interactive ? 'both' : undefined}
  movableDests={dests}
  turnColor={turn}
  onMove={handleMove}
  fit="width"
/>