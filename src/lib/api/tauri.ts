// src/lib/api/tauri.ts

const { invoke } = window.__TAURI__.core;

// ===== Users =====
export async function getUsers(): Promise<User[]> {
    return await invoke('get_users');
}

export async function createUser(name: string): Promise<User> {
    return await invoke('create_user', { name });
}

export async function deleteUser(userId: number): Promise<void> {
    return await invoke('delete_user', { userId });
}

export async function linkLichess(userId: number, lichessUsername: string): Promise<User> {
    return await invoke('link_lichess', { userId, lichessUsername });
}

// ===== Repertoires =====
export async function getRepertoires(userId: number): Promise<Repertoire[]> {
    return await invoke('get_repertoires', { userId });
}

export async function createRepertoire(params: {
    userId: number;
    name: string;
    color: string;
    timeControl?: string;
    ratingMin?: number;
    ratingMax?: number;
    minFrequency?: number;
}): Promise<Repertoire> {
    return await invoke('create_repertoire', params);
}

export async function deleteRepertoire(repId: number): Promise<void> {
    return await invoke('delete_repertoire', { repId });
}

export async function updateRepertoire(params: {
  id: number;
  name?: string;
  color?: string;
  timeControl?: string;
  ratingMin?: number;
  ratingMax?: number;
  minFrequency?: number;
}): Promise<Repertoire> {
  return await invoke('update_repertoire', {
    id: params.id,
    name: params.name ?? null,
    color: params.color ?? null,
    timeControl: params.timeControl ?? null,
    ratingMin: params.ratingMin ?? null,
    ratingMax: params.ratingMax ?? null,
    minFrequency: params.minFrequency ?? null,
  });
}

// ===== Types =====
  export interface User {
    id: number;
    name: string;
    lichess_username: string | null;
    lichess_token: string | null;
    lichess_id: string | null;
    rating_blitz: number | null;
    rating_rapid: number | null;
    rating_bullet: number | null;
    rating_classical: number | null;
    created_at: string;
  }

export interface Repertoire {
    id: number;
    user_id: number;
    name: string;
    color: string;
    time_control: string | null;
    rating_min: number;
    rating_max: number;
    min_frequency: number;
    created_at: string;
}

// ===== Nodes =====
export async function getRepertoireTree(repertoireId: number): Promise<NodeTree[]> {
    return await invoke('get_repertoire_tree', { repertoireId });
}

export async function getChildren(repertoireId: number, parentId?: number): Promise<Node[]> {
    return await invoke('get_children', { repertoireId, parentId });
}

export async function addMove(params: {
  repertoireId: number;
  parentId?: number;
  moveUci: string;
  moveSan?: string;        // <-- добавь эту строку
  isPlayerMove: boolean;
}): Promise<Node> {
  return await invoke('add_move', params);
}

export async function deleteNode(nodeId: number): Promise<void> {
    return await invoke('delete_node', { nodeId });
}

export async function updateNodeComment(nodeId: number, comment?: string): Promise<Node> {
    return await invoke('update_node_comment', { nodeId, comment });
}

export async function updateNodeAnnotation(params: {
    nodeId: number;
    annotation?: string;
    isCommonMistake: boolean;
    isTrap: boolean;
    isBookmark: boolean;
}): Promise<Node> {
    return await invoke('update_node_annotation', params);
}

// ===== Types =====
export interface Node {
    id: number;
    repertoire_id: number;
    parent_id: number | null;
    fen: string;
    move_uci: string;
    move_san: string;
    is_player_move: boolean;
    color: string;
    depth: number;
    total_games: number;
    white_wins: number;
    draws: number;
    black_wins: number;
    frequency: number;
    engine_eval: number | null;
    engine_best_move: string | null;
    annotation: string | null;
    is_common_mistake: boolean;
    is_trap: boolean;
    is_bookmark: boolean;
    comment: string | null;
    created_at: string;
    updated_at: string;
}

export interface NodeTree {
    id: number;
    repertoire_id: number;
    parent_id: number | null;
    fen: string;
    move_uci: string;
    move_san: string;
    is_player_move: boolean;
    color: string;
    depth: number;
    total_games: number;
    white_wins: number;
    draws: number;
    black_wins: number;
    frequency: number;
    engine_eval: number | null;
    engine_best_move: string | null;
    annotation: string | null;
    is_common_mistake: boolean;
    is_trap: boolean;
    is_bookmark: boolean;
    comment: string | null;
    created_at: string;
    updated_at: string;
    children: NodeTree[];
}

// ===== PGN =====
export interface ImportNode {
  move_uci: string;
  move_san: string;
  fen: string;
  is_player_move: boolean;
  comment?: string | null;
  children: ImportNode[];
}

export async function exportPgn(repertoireId: number): Promise<string> {
  return await invoke('export_pgn', { repertoireId });
}

export async function importPgnTree(
  repertoireId: number,
  nodes: ImportNode[]
): Promise<void> {
  return await invoke('import_pgn_tree', { repertoireId, nodes });
}

export async function readTextFile(path: string): Promise<string> {
  return await invoke('read_text_file', { path });
}

export async function writeTextFile(path: string, content: string): Promise<void> {
  return await invoke('write_text_file', { path, content });
}

// Engine

export async function getSettings(): Promise<Record<string, string>> {
  return await invoke('get_settings');
}

export async function setSetting(
  key: string,
  value: string | number
): Promise<void> {
  await invoke('set_setting', { key, value: String(value) });
}

export async function checkStockfish(path: string): Promise<string> {
  return await invoke('check_stockfish', { path });
}

export async function startEngine(): Promise<string> {
  return await invoke('start_engine');
}

export async function stopEngine(): Promise<void> {
  await invoke('stop_engine');
}

export interface EvalResult {
  best_move: string;
  score_cp: number | null;
  mate_in: number | null;
}

export async function analyzePosition(fen: string): Promise<EvalResult> {
  return await invoke('analyze_position', { fen });
}

export interface ExplorerMove {
  uci: string;
  san: string;
  count: number;
  frequency_pct: number;
  white: number;
  draws: number;
  black: number;
}

export interface ExplorerResult {
  total: number;
  white: number;
  draws: number;
  black: number;
  moves: ExplorerMove[];
}

export async function getExplorerMoves(params: {
  userId: number;
  fen: string;
  speeds: string;
  ratingMin: number;
  ratingMax: number;
  moves?: number;
  minFrequencyPct: number;
}): Promise<ExplorerResult> {
  return await invoke('get_explorer_moves', {
    userId: params.userId,
    fen: params.fen,
    speeds: params.speeds,
    ratingMin: params.ratingMin,
    ratingMax: params.ratingMax,
    moves: params.moves ?? 12,
    minFrequencyPct: params.minFrequencyPct,
  });
}

export async function exchangeLichessCode(
  code: string,
  codeVerifier: string,
  redirectUri: string
): Promise<User> {
  return await invoke('exchange_lichess_code', {
    code,
    codeVerifier,
    redirectUri,
  });
}