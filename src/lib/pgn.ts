import { Chess } from 'chess.js';
import { parse } from '@mliebelt/pgn-parser';
import type { ImportNode } from '$lib/api/tauri';

const START_FEN = 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1';

function processMoves(
  moves: any[],
  parentFen: string,
  siblings: ImportNode[],
  repertoireColor: 'white' | 'black'
) {
  let currentFen = parentFen;
  let currentSiblings = siblings;

  for (const move of moves) {
    const san = move.notation;
    if (!san) continue;

    const chess = new Chess(currentFen);
    let result;
    try {
      result = chess.move(san);
    } catch (e) {
      console.warn('Пропущен невалидный ход PGN:', san, 'в позиции', currentFen);
      break;
    }

    const fenAfter = chess.fen();
    const prevTurn = currentFen.split(' ')[1] === 'b' ? 'black' : 'white';
    const isPlayerMove = prevTurn === repertoireColor;

    const node: ImportNode = {
      move_uci: result.from + result.to + (result.promotion || ''),
      move_san: result.san,
      fen: fenAfter,
      is_player_move: isPlayerMove,
      comment: move.comment ?? null,
      children: [],
    };

    currentSiblings.push(node);

    // Вариации этого хода — альтернативы ему самому,
    // поэтому они идут в тот же список соседей.
    if (Array.isArray(move.variations) && move.variations.length > 0) {
      for (const variation of move.variations) {
        if (Array.isArray(variation)) {
          processMoves(variation, currentFen, currentSiblings, repertoireColor);
        }
      }
    }

    currentFen = fenAfter;
    currentSiblings = node.children;
  }
}

export function parsePgnToImportTree(
  pgnText: string,
  repertoireColor: 'white' | 'black'
): ImportNode[] {
  const parsed: any = parse(pgnText, { startRule: 'games' });
  const games = Array.isArray(parsed) ? parsed : [parsed];

  const roots: ImportNode[] = [];

  for (const game of games) {
    const moves = game?.moves;
    if (Array.isArray(moves) && moves.length > 0) {
      processMoves(moves, START_FEN, roots, repertoireColor);
    }
  }

  return roots;
}