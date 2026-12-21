import { Chess } from 'chess.js';
import type { ImportNode } from '$lib/api/tauri';

const START_FEN = 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1';

function cleanSan(raw: string): string {
  let san = raw.replace(/[!?]+$/g, '');
  san = san.replace(/^0-0-0$/, 'O-O-O').replace(/^0-0$/, 'O-O');
  return san;
}

function isMoveNumber(token: string): boolean {
  return /^\d+\.(\.\.)?$/.test(token) || /^\d+\.\.\.$/.test(token);
}

function isResult(token: string): boolean {
  return token === '*' || token === '1-0' || token === '0-1' || token === '1/2-1/2';
}

interface Context {
  siblings: ImportNode[];
  fen: string;
  lastPrevSiblings: ImportNode[];
  lastPrevFen: string;
  lastNode: ImportNode | null;
}

export function parsePgnToImportTree(
  pgnText: string,
  repertoireColor: 'white' | 'black'
): ImportNode[] {
  const roots: ImportNode[] = [];
  let siblings: ImportNode[] = roots;
  let fen = START_FEN;
  let lastPrevSiblings: ImportNode[] = roots;
  let lastPrevFen = START_FEN;
  let lastNode: ImportNode | null = null;

  const stack: Context[] = [];

  let i = 0;
  const len = pgnText.length;

  while (i < len) {
    const ch = pgnText[i];

    if (/\s/.test(ch)) {
      i++;
      continue;
    }

    // комментарий { ... }
    if (ch === '{') {
      const end = pgnText.indexOf('}', i);
      const comment = end === -1 ? pgnText.slice(i + 1) : pgnText.slice(i + 1, end);
      if (lastNode) {
        lastNode.comment =
          (lastNode.comment ? lastNode.comment + ' ' : '') + comment.trim();
      }
      i = end === -1 ? len : end + 1;
      continue;
    }

    // открытие вариации
    if (ch === '(') {
      stack.push({ siblings, fen, lastPrevSiblings, lastPrevFen, lastNode });
      siblings = lastPrevSiblings;
      fen = lastPrevFen;
      i++;
      continue;
    }

    // закрытие вариации
    if (ch === ')') {
      const ctx = stack.pop();
      if (ctx) {
        siblings = ctx.siblings;
        fen = ctx.fen;
        lastPrevSiblings = ctx.lastPrevSiblings;
        lastPrevFen = ctx.lastPrevFen;
        lastNode = ctx.lastNode;
      }
      i++;
      continue;
    }

    // заголовок [ ... ]
    if (ch === '[') {
      const end = pgnText.indexOf(']', i);
      i = end === -1 ? len : end + 1;
      continue;
    }

    // токен до пробела или скобки
    let j = i;
    while (
      j < len &&
      !/\s/.test(pgnText[j]) &&
      pgnText[j] !== '(' &&
      pgnText[j] !== ')' &&
      pgnText[j] !== '{' &&
      pgnText[j] !== '}'
    ) {
      j++;
    }

    let token = pgnText.slice(i, j);
    i = j;

    if (/^\$\d+$/.test(token)) continue; // NAG
    if (isMoveNumber(token)) continue;
    if (isResult(token)) continue;

    // "1.e4" или "1...e5" без пробела
    const numPrefix = token.match(/^\d+\.(?:\.\.)?(.+)$/);
    if (numPrefix) token = numPrefix[1];

    const san = cleanSan(token);
    if (!san) continue;

    const chess = new Chess(fen);
    let result;
    try {
      result = chess.move(san);
    } catch {
      try {
        result = chess.move(san.replace(/=/, ''));
      } catch {
        console.warn('Не удалось применить ход PGN:', token, 'в позиции', fen);
        continue;
      }
    }

    const fenAfter = chess.fen();
    const prevTurn = fen.split(' ')[1] === 'b' ? 'black' : 'white';
    const isPlayerMove = prevTurn === repertoireColor;

    const node: ImportNode = {
      move_uci: result.from + result.to + (result.promotion || ''),
      move_san: result.san,
      fen: fenAfter,
      is_player_move: isPlayerMove,
      comment: null,
      children: [],
    };

    siblings.push(node);
    lastPrevSiblings = siblings;
    lastPrevFen = fen;
    lastNode = node;
    siblings = node.children;
    fen = fenAfter;
  }

  return roots;
}