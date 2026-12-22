<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { Chess } from 'chess.js';
  import ChessBoard from '$lib/components/ChessBoard.svelte';
  import RepertoireTree from '$lib/components/RepertoireTree.svelte';
  import { currentRepertoire, currentUser } from '$lib/stores/app';
  import { getRepertoireTree, addMove, deleteNode } from '$lib/api/tauri';
  import type { NodeTree, Repertoire } from '$lib/api/tauri';
  import { START_FEN } from '$lib/chess';
  import { open, save } from '@tauri-apps/plugin-dialog';
  import {
    exportPgn,
    importPgnTree,
    readTextFile,
    writeTextFile,
    updateRepertoire,
    getExplorerMoves,
    type ExplorerMove,
  } from '$lib/api/tauri';
  import { parsePgnToImportTree } from '$lib/pgn';
  import { analyzePosition, type EvalResult } from '$lib/api/tauri';
  import { getSettings, setSetting } from '$lib/api/tauri';

  let repertoire = $state<Repertoire | null>(null);
  let tree = $state<NodeTree[]>([]);
  let selectedNode = $state<NodeTree | null>(null);
  let currentFen = $state(START_FEN);
  let boardOrientation = $state<'white' | 'black'>('white');

  // Размер доски
  const MIN_BOARD = 280;
  const DEFAULT_BOARD = 520;
  let boardSize = $state(DEFAULT_BOARD);
  let isResizing = $state(false);
  let resizeStartX = 0;
  let resizeStartY = 0;
  let resizeStartSize = DEFAULT_BOARD;

  // Ширина левой панели (дерева) + разделитель
  const MIN_TREE = 220;
  const MAX_TREE = 620;
  const DEFAULT_TREE = 340;
  let treeWidth = $state(DEFAULT_TREE);
  let isTreeResizing = $state(false);
  let treeResizeStartX = 0;
  let treeResizeStartWidth = DEFAULT_TREE;

  // ===== Фильтры репертуара =====
  const ALL_SPEEDS = ['bullet', 'blitz', 'rapid', 'classical'] as const;
  type Speed = (typeof ALL_SPEEDS)[number];

  const SPEED_LABELS: Record<Speed, string> = {
    bullet: 'Bullet',
    blitz: 'Blitz',
    rapid: 'Rapid',
    classical: 'Classical',
  };

  const FREQ_OPTIONS = [
    { value: 0.1, label: '0.1% · 1 из 1000' },
    { value: 0.25, label: '0.25% · 1 из 400' },
    { value: 0.5, label: '0.5% · 1 из 200' },
    { value: 1, label: '1% · 1 из 100' },
    { value: 2, label: '2% · 1 из 50' },
    { value: 5, label: '5% · 1 из 20' },
  ];

  const DEFAULT_FILTERS = {
    speeds: ['blitz', 'rapid'] as Speed[],
    ratingMin: 1600,
    ratingMax: 2200,
    frequency: 1,
  };

  let filterSpeeds = $state<Speed[]>([...DEFAULT_FILTERS.speeds]);
  let filterRatingMin = $state(DEFAULT_FILTERS.ratingMin);
  let filterRatingMax = $state(DEFAULT_FILTERS.ratingMax);
  let filterFrequency = $state(DEFAULT_FILTERS.frequency);
  let filtersLoaded = $state(false);
  let filtersRepertoireId: number | null = null;
  let filterSaveTimer: ReturnType<typeof setTimeout> | null = null;

  function filterKey(id: number, suffix: string): string {
    return `filter_${id}_${suffix}`;
  }

  function applyFiltersFromRepertoire() {
    const rep = repertoire;
    if (!rep) return;

    const rawSpeeds = rep.time_control ?? 'blitz,rapid';
    const parsed = String(rawSpeeds)
      .split(',')
      .map((s) => s.trim())
      .filter((x): x is Speed => (ALL_SPEEDS as readonly string[]).includes(x));

    filterSpeeds = parsed.length ? parsed : [...DEFAULT_FILTERS.speeds];
    filterRatingMin = rep.rating_min ?? DEFAULT_FILTERS.ratingMin;
    filterRatingMax = rep.rating_max ?? DEFAULT_FILTERS.ratingMax;
    filterFrequency = (rep.min_frequency ?? DEFAULT_FILTERS.frequency / 100) * 100;

    filtersLoaded = true;
    filtersRepertoireId = rep.id;
  }

  function toggleSpeed(speed: Speed) {
    if (filterSpeeds.includes(speed)) {
      if (filterSpeeds.length <= 1) return;
      filterSpeeds = filterSpeeds.filter((s) => s !== speed);
    } else {
      filterSpeeds = [...filterSpeeds, speed];
    }
    scheduleFilterSave();
  }

  function scheduleFilterSave() {
    if (!filtersLoaded) return;
    const rep = repertoire;
    if (!rep) return;

    const repId = rep.id;

    if (filterSaveTimer) clearTimeout(filterSaveTimer);
    filterSaveTimer = setTimeout(async () => {
      try {
        const updated = await updateRepertoire({
          id: repId,
          timeControl: filterSpeeds.join(','),
          ratingMin: filterRatingMin,
          ratingMax: filterRatingMax,
          minFrequency: filterFrequency / 100,
        });
        repertoire = updated;
        currentRepertoire.set(updated);
      } catch (e) {
        console.error('Не удалось обновить репертуар:', e);
      }
    }, 300);
  }

  // Оценка позиции от Stockfish
  let evalResult = $state<EvalResult | null>(null);
  let evalLoading = $state(false);
  let pendingEvalFen = $state<string | null>(null);
  let lastAnalyzedFen = '';

  onMount(async () => {
    if ($currentRepertoire) {
      repertoire = $currentRepertoire;
      boardOrientation = repertoire.color === 'black' ? 'black' : 'white';
      applyFiltersFromRepertoire();
      await loadTree();
    }
  });

  $effect(() => {
    const id = repertoire?.id;
    if (id && id !== filtersRepertoireId) {
      applyFiltersFromRepertoire();
    }
  });

  onDestroy(() => {
    stopResize();
    stopTreeResize();
  });

  function flipBoard() {
    boardOrientation = boardOrientation === 'white' ? 'black' : 'white';
  }

  function findNode(nodes: NodeTree[], id: number): NodeTree | null {
    for (const n of nodes) {
      if (n.id === id) return n;
      const found = findNode(n.children, id);
      if (found) return found;
    }
    return null;
  }

  function normalizeTreeSans(nodes: NodeTree[], parentFen: string) {
    for (const node of nodes) {
      const uci = node.move_uci;
      if (uci && /^[a-h][1-8][a-h][1-8][qrbn]?$/i.test(uci)) {
        try {
          const chess = new Chess(parentFen);
          const res = chess.move({
            from: uci.slice(0, 2),
            to: uci.slice(2, 4),
            promotion: uci.length > 4 ? uci[4] : undefined,
          });
          if (res?.san) node.move_san = res.san;
        } catch {
          // оставляем как есть
        }
      }
      normalizeTreeSans(node.children, node.fen || parentFen);
    }
  }

  async function loadTree() {
    previewFen = null;
    if (!repertoire) return;

    tree = await getRepertoireTree(repertoire.id);
    normalizeTreeSans(tree, START_FEN);

    if (selectedNode) {
      const fresh = findNode(tree, selectedNode.id);
      if (fresh) {
        selectedNode = fresh;
        currentFen = fresh.fen;
      } else {
        selectedNode = null;
        currentFen = START_FEN;
      }
    }
  }

  function handleSelectNode(node: NodeTree) {
    previewFen = null;
    selectedNode = node;
    currentFen = node.fen;
  }

  function normalizeUci(uci: string): string {
    return uci.trim().toLowerCase();
  }

  async function handleAddMove(move: { from: string; to: string; promotion?: string }) {
    previewFen = null;
    if (!repertoire) return false;

    const moveUci = normalizeUci(move.from + move.to + (move.promotion || ''));

    const siblings = selectedNode ? selectedNode.children : tree;
    const existingChild = siblings.find(
      (child) => normalizeUci(child.move_uci) === moveUci
    );

    if (existingChild) {
      handleSelectNode(existingChild);
      return true;
    }

    const prevFen = currentFen;
    let nextFen: string;
    let moveSan: string;

    try {
      const chess = new Chess(currentFen);
      const moveObj: { from: string; to: string; promotion?: string } = {
        from: move.from,
        to: move.to,
      };
      if (move.promotion) moveObj.promotion = move.promotion;

      const result = chess.move(moveObj);
      nextFen = chess.fen();
      moveSan = result.san;
    } catch (e) {
      console.error('Невалидный ход:', e);
      return false;
    }

    currentFen = nextFen;

    const prevTurn = prevFen.split(' ')[1] === 'b' ? 'black' : 'white';
    const isPlayerMove = prevTurn === repertoire.color;

    const parentId = selectedNode?.id ?? undefined;

    try {
      const newNode = await addMove({
        repertoireId: repertoire.id,
        parentId,
        moveUci,
        moveSan,
        isPlayerMove,
      });

      await loadTree();

      const found = findNode(tree, newNode.id);
      if (found) {
        selectedNode = found;
        currentFen = found.fen;
      }

      return true;
    } catch (error) {
      console.error('Ошибка добавления хода:', error);
      currentFen = prevFen;
      alert(`Невозможно добавить ход: ${error}`);
      return false;
    }
  }

  async function handleDeleteNode(node: NodeTree) {
    try {
      const wasSelected = selectedNode?.id === node.id;
      await deleteNode(node.id);

      if (wasSelected) {
        selectedNode = null;
        currentFen = START_FEN;
      }

      await loadTree();
    } catch (error) {
      console.error('Ошибка удаления:', error);
    }
  }

  function handleBackToStart() {
    previewFen = null;
    selectedNode = null;
    currentFen = START_FEN;
  }

  // --- Ресайз доски (правый нижний угол) ---

  function getMaxBoardSize(): number {
    const byHeight = typeof window !== 'undefined' ? window.innerHeight - 190 : 800;
    const byWidth = typeof window !== 'undefined' ? window.innerWidth - 430 : 800;
    return Math.max(MIN_BOARD, Math.min(820, byHeight, byWidth));
  }

  function startResize(e: PointerEvent) {
    e.preventDefault();
    e.stopPropagation();
    isResizing = true;
    resizeStartX = e.clientX;
    resizeStartY = e.clientY;
    resizeStartSize = boardSize;
    (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
    window.addEventListener('pointermove', onResizeMove);
    window.addEventListener('pointerup', stopResize);
    window.addEventListener('pointercancel', stopResize);
  }

  function onResizeMove(e: PointerEvent) {
    if (!isResizing) return;
    const dx = e.clientX - resizeStartX;
    const dy = e.clientY - resizeStartY;
    const delta = Math.max(dx, dy);
    const next = Math.round(resizeStartSize + delta);
    boardSize = Math.max(MIN_BOARD, Math.min(getMaxBoardSize(), next));
  }

  function stopResize() {
    if (!isResizing) return;
    isResizing = false;
    window.removeEventListener('pointermove', onResizeMove);
    window.removeEventListener('pointerup', stopResize);
    window.removeEventListener('pointercancel', stopResize);
  }

  function resetBoardSize() {
    boardSize = Math.min(DEFAULT_BOARD, getMaxBoardSize());
  }

  function handleHandleKeydown(e: KeyboardEvent) {
    const step = e.shiftKey ? 40 : 20;
    let next = boardSize;

    if (e.key === 'ArrowDown' || e.key === 'ArrowRight') next += step;
    else if (e.key === 'ArrowUp' || e.key === 'ArrowLeft') next -= step;
    else return;

    e.preventDefault();
    boardSize = Math.max(MIN_BOARD, Math.min(getMaxBoardSize(), next));
  }

  // --- Ресайз ширины дерева (вертикальный разделитель) ---

  function getMaxTreeWidth(): number {
    const byWindow = typeof window !== 'undefined' ? window.innerWidth - 360 : MAX_TREE;
    return Math.max(MIN_TREE, Math.min(MAX_TREE, byWindow));
  }

  function startTreeResize(e: PointerEvent) {
    e.preventDefault();
    e.stopPropagation();
    isTreeResizing = true;
    treeResizeStartX = e.clientX;
    treeResizeStartWidth = treeWidth;
    (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
    window.addEventListener('pointermove', onTreeResizeMove);
    window.addEventListener('pointerup', stopTreeResize);
    window.addEventListener('pointercancel', stopTreeResize);
  }

  function onTreeResizeMove(e: PointerEvent) {
    if (!isTreeResizing) return;
    const dx = e.clientX - treeResizeStartX;
    const next = Math.round(treeResizeStartWidth + dx);
    treeWidth = Math.max(MIN_TREE, Math.min(getMaxTreeWidth(), next));
  }

  function stopTreeResize() {
    if (!isTreeResizing) return;
    isTreeResizing = false;
    window.removeEventListener('pointermove', onTreeResizeMove);
    window.removeEventListener('pointerup', stopTreeResize);
    window.removeEventListener('pointercancel', stopTreeResize);
  }

  function resetTreeWidth() {
    treeWidth = Math.min(DEFAULT_TREE, getMaxTreeWidth());
  }

  function handleDividerKeydown(e: KeyboardEvent) {
    const step = e.shiftKey ? 40 : 20;
    let next = treeWidth;

    if (e.key === 'ArrowRight') next += step;
    else if (e.key === 'ArrowLeft') next -= step;
    else return;

    e.preventDefault();
    treeWidth = Math.max(MIN_TREE, Math.min(getMaxTreeWidth(), next));
  }

  async function handleExportPgn() {
    if (!repertoire) return;
    try {
      const path = await save({
        defaultPath: `${repertoire.name}.pgn`,
        filters: [{ name: 'PGN', extensions: ['pgn'] }],
      });
      if (!path) return;

      const pgn = await exportPgn(repertoire.id);
      await writeTextFile(path, pgn);
      alert('PGN экспортирован');
    } catch (e) {
      console.error(e);
      alert(`Ошибка экспорта PGN: ${e}`);
    }
  }

  async function handleImportPgn() {
    if (!repertoire) return;
    try {
      const picked = await open({
        multiple: false,
        filters: [{ name: 'PGN', extensions: ['pgn'] }],
      });
      if (!picked || Array.isArray(picked)) return;

      const text = await readTextFile(picked);
      const color: 'white' | 'black' =
        repertoire.color === 'black' ? 'black' : 'white';
      const nodes = parsePgnToImportTree(text, color);

      if (nodes.length === 0) {
        alert('В PGN не найдено ходов');
        return;
      }

      await importPgnTree(repertoire.id, nodes);
      await loadTree();
      alert('PGN импортирован');
    } catch (e) {
      console.error(e);
      alert(`Ошибка импорта PGN: ${e}`);
    }
  }

  async function runEval(fen: string) {
    if (evalLoading) {
      pendingEvalFen = fen;
      return;
    }
    evalLoading = true;
    lastAnalyzedFen = fen;
    try {
      const res = await analyzePosition(fen);
      if (lastAnalyzedFen === fen && currentFen === fen) {
        evalResult = res;
      }
    } catch {
      evalResult = null;
    } finally {
      evalLoading = false;
      const pending = pendingEvalFen;
      pendingEvalFen = null;
      if (pending && pending !== lastAnalyzedFen) {
        runEval(pending);
      }
    }
  }

  function formatEval(r: EvalResult | null, fen: string): string {
    if (!r) return '—';
    // Оценка Stockfish даётся с точки зрения стороны, чей ход.
    // Приводим к белым: если ход чёрных — меняем знак.
    const side = fen.split(' ')[1] === 'b' ? -1 : 1;

    if (r.mate_in !== null) {
      const m = r.mate_in * side;
      return m > 0 ? `#${m}` : `#-${Math.abs(m)}`;
    }
    if (r.score_cp === null) return '—';
    const cp = r.score_cp * side;
    const v = cp / 100;
    return (v >= 0 ? '+' : '') + v.toFixed(2);
  }

  $effect(() => {
    const fen = currentFen;
    const t = setTimeout(() => runEval(fen), 400);
    return () => clearTimeout(t);
  });

  let editingName = $state(false);
  let nameDraft = $state('');

  function startRename() {
    if (!repertoire) return;
    nameDraft = repertoire.name;
    editingName = true;
  }

  async function saveName() {
    const rep = repertoire;
    const name = nameDraft.trim();
    if (!rep || !name) {
      editingName = false;
      return;
    }
    try {
      const updated = await updateRepertoire({ id: rep.id, name });
      repertoire = updated;
      currentRepertoire.set(updated);
    } catch (e) {
      console.error('Не удалось переименовать:', e);
    }
    editingName = false;
  }

  function cancelRename() {
    editingName = false;
    nameDraft = '';
  }

  async function toggleColor() {
    const rep = repertoire;
    if (!rep) return;
    const newColor = rep.color === 'white' ? 'black' : 'white';
    try {
      const updated = await updateRepertoire({ id: rep.id, color: newColor });
      repertoire = updated;
      currentRepertoire.set(updated);
      boardOrientation = newColor;
    } catch (e) {
      console.error('Не удалось сменить цвет:', e);
    }
  }

    // ===== Ходы из Lichess Explorer =====
  let explorerMoves = $state<ExplorerMove[]>([]);
  let explorerTotal = $state(0);
  let explorerWdl = $state({ white: 0, draws: 0, black: 0 });
  let explorerLoading = $state(false);
  let explorerError = $state<string | null>(null);
  let explorerRequestId = 0;

  type MoveEval = {
    cp?: number | null;
    mate?: number | null;
    label?: string; // '??', '?', '!?', '!' — для будущей пометки ошибок
  };

  type ExplorerRow = ExplorerMove & {
    child: NodeTree | undefined;
    wdl: { whitePct: number; drawPct: number; blackPct: number };
    eval?: MoveEval | null; // задел под Stockfish MultiPV
  }

  let previewFen = $state<string | null>(null);

  function handleMoveHover(m: ExplorerRow | null) {
    if (!m) {
      previewFen = null;
      return;
    }
    try {
      const chess = new Chess(currentFen);
      chess.move({
        from: m.uci.slice(0, 2),
        to: m.uci.slice(2, 4),
        promotion: m.uci.length > 4 ? m.uci[4] : undefined,
      });
      previewFen = chess.fen();
    } catch {
      previewFen = null;
    }
  }

  function formatGameCount(n: number): string {
    if (n >= 1_000_000_000) {
      const v = (n / 1_000_000_000).toFixed(1).replace('.', ',');
      return `${v.endsWith(',0') ? v.slice(0, -2) : v} млрд`;
    }
    if (n >= 1_000_000) {
      const v = (n / 1_000_000).toFixed(1).replace('.', ',');
      return `${v.endsWith(',0') ? v.slice(0, -2) : v} млн`;
    }
    if (n >= 1_000) {
      return `${Math.round(n / 1_000)} тыс.`;
    }
    return String(n);
  }

  let explorerRows = $derived.by<ExplorerRow[]>(() => {
    const siblings = selectedNode ? selectedNode.children : tree;
    const byUci = new Map<string, NodeTree>();
    for (const c of siblings) {
      byUci.set(normalizeUci(c.move_uci), c);
    }
    return explorerMoves.map((m) => {
      const total = m.white + m.draws + m.black;
      const wdl =
        total > 0
          ? {
              whitePct: (m.white / total) * 100,
              drawPct: (m.draws / total) * 100,
              blackPct: (m.black / total) * 100,
            }
          : { whitePct: 0, drawPct: 0, blackPct: 0 };

      return {
        ...m,
        child: byUci.get(normalizeUci(m.uci)),
        wdl,
        eval: null,
      };
    });
  });

  let turnLabel = $derived.by(() => {
    if (!repertoire) return 'Ходы';
    const turn = currentFen.split(' ')[1] === 'b' ? 'black' : 'white';
    return turn === repertoire.color ? 'Ваши ходы' : 'Ходы соперника';
  });

  function handleExplorerMoveClick(m: ExplorerMove, child: NodeTree | undefined) {
    if (child) {
      handleSelectNode(child);
      return;
    }
    const from = m.uci.slice(0, 2);
    const to = m.uci.slice(2, 4);
    const promotion = m.uci.length > 4 ? m.uci[4] : undefined;
    handleAddMove({ from, to, promotion });
  }

  async function loadExplorer() {
    const user = $currentUser;
    if (!repertoire || !user) {
      explorerLoading = false;
      explorerMoves = [];
      explorerError = null;
      return;
    }

    const reqId = ++explorerRequestId;
    explorerLoading = true;
    explorerError = null;

    try {
      const res = await getExplorerMoves({
        userId: user.id,
        fen: currentFen,
        speeds: filterSpeeds.join(','),
        ratingMin: filterRatingMin,
        ratingMax: filterRatingMax,
        moves: 12,
        minFrequencyPct: filterFrequency,
      });
      if (reqId !== explorerRequestId) return;
      explorerMoves = res.moves;
      explorerTotal = res.total;
      explorerWdl = { white: res.white, draws: res.draws, black: res.black };
    } catch (e) {
      if (reqId !== explorerRequestId) return;
      explorerError = String(e);
      explorerMoves = [];
    } finally {
      if (reqId === explorerRequestId) explorerLoading = false;
    }
  }

  $effect(() => {
    void repertoire;
    void $currentUser;
    void currentFen;
    void filterSpeeds;
    void filterRatingMin;
    void filterRatingMax;
    void filterFrequency;
    const t = setTimeout(() => loadExplorer(), 300);
    return () => clearTimeout(t);
  });
</script>

<div class="editor">
  <div class="editor-content">
    <!-- ЛЕВАЯ КОЛОНКА: дерево + инфо о репертуаре -->
    <aside class="tree-panel" style:width={`${treeWidth}px`}>
      <div class="panel-header">
        <h3>Дерево ходов</h3>
        <button onclick={handleBackToStart} class="btn-small">
          🏠 Начало
        </button>
      </div>

      {#if repertoire}
        <div class="tree-repertoire">
          {#if editingName}
            <input
              class="rep-name-input"
              bind:value={nameDraft}
              onkeydown={(e) => {
                if (e.key === 'Enter') saveName();
                if (e.key === 'Escape') cancelRename();
              }}
            />
            <button class="icon-btn" onclick={saveName} title="Сохранить">✓</button>
            <button class="icon-btn" onclick={cancelRename} title="Отмена">✕</button>
          {:else}
            <span class="rep-name" title={repertoire.name}>{repertoire.name}</span>
            <button class="icon-btn" onclick={startRename} title="Переименовать">✏️</button>
            <button class="rep-color-btn" onclick={toggleColor} title="Сменить цвет">
              {repertoire.color === 'white' ? '⬜ Белые' : '⬛ Чёрные'}
            </button>
          {/if}
        </div>
      {/if}

      <div class="tree-filters">
        <div class="filter-row">
          <span class="filter-label">Контроль</span>
          <div class="speed-chips">
            {#each ALL_SPEEDS as speed}
              <button
                type="button"
                class={['chip', filterSpeeds.includes(speed) && 'active']}
                onclick={() => toggleSpeed(speed)}
              >
                {SPEED_LABELS[speed]}
              </button>
            {/each}
          </div>
        </div>

        <div class="filter-row">
          <span class="filter-label">Рейтинг</span>
          <div class="rating-row">
            <input
              type="number"
              min="800"
              max="3000"
              step="100"
              bind:value={filterRatingMin}
              onchange={scheduleFilterSave}
            />
            <span class="rating-dash">–</span>
            <input
              type="number"
              min="800"
              max="3000"
              step="100"
              bind:value={filterRatingMax}
              onchange={scheduleFilterSave}
            />
          </div>
        </div>

        <div class="filter-row">
          <span class="filter-label">Частота</span>
          <select class="freq-select" bind:value={filterFrequency} onchange={scheduleFilterSave}>
            {#each FREQ_OPTIONS as opt}
              <option value={opt.value}>{opt.label}</option>
            {/each}
          </select>
        </div>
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
    </aside>

    <!-- ВЕРТИКАЛЬНЫЙ РАЗДЕЛИТЕЛЬ -->
    <div
      class={['split-divider', isTreeResizing && 'active']}
      role="slider"
      aria-orientation="horizontal"
      aria-label="Ширина дерева ходов"
      aria-valuemin={MIN_TREE}
      aria-valuemax={getMaxTreeWidth()}
      aria-valuenow={treeWidth}
      tabindex="0"
      onpointerdown={startTreeResize}
      ondblclick={resetTreeWidth}
      onkeydown={handleDividerKeydown}
      title="Потяни влево/вправо. Двойной клик — сброс"
    >
      <span class="divider-grip"></span>
    </div>

    <!-- CРЕДНЯЯ КОЛОНКА: доска -->
    <main class="board-panel">
      <div class="board-controls">
        <button onclick={flipBoard} class="btn-small">
          ⟳ Перевернуть
        </button>
        <button onclick={handleImportPgn} class="btn-small">
          📥 Импорт PGN
        </button>
        <button onclick={handleExportPgn} class="btn-small">
          📤 Экспорт PGN
        </button>
        <span class="size-badge">{boardSize}×{boardSize}</span>
        <span class={['eval-badge', evalLoading && 'loading']}>
          📊
          {#if evalLoading}
            …
          {:else if evalResult}
            {formatEval(evalResult, currentFen)}
          {:else}
            —
          {/if}
        </span>
      </div>

      <div class="board-frame">
        <div
          class="board-wrapper"
          style:width={`${boardSize}px`}
          style:height={`${boardSize}px`}
        >
          <ChessBoard
            fen={previewFen ?? currentFen}
            orientation={boardOrientation}
            interactive={!previewFen}
            onMove={handleAddMove}
          />
        </div>

        <!-- Lichess-style ручка ресайза доски -->
        <div
          class={['resize-handle', isResizing && 'active']}
          role="slider"
          aria-label="Размер доски"
          aria-valuemin={MIN_BOARD}
          aria-valuemax={getMaxBoardSize()}
          aria-valuenow={boardSize}
          tabindex="0"
          onpointerdown={startResize}
          ondblclick={resetBoardSize}
          onkeydown={handleHandleKeydown}
          title="Потяни для изменения размера. Двойной клик — сброс"
        >
          <svg viewBox="0 0 18 18" width="18" height="18" aria-hidden="true">
            <path
              d="M3 15 L15 3 M7 15 L15 7 M11 15 L15 11"
              fill="none"
              stroke="currentColor"
              stroke-width="1.8"
              stroke-linecap="round"
            />
          </svg>
        </div>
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
    </main>
    <aside class="moves-panel">
      <div class="moves-header">
        <h3>{turnLabel}</h3>
        {#if explorerLoading}
          <span class="moves-loading">…</span>
        {/if}
      </div>

      {#if explorerError}
        <p class="moves-error">{explorerError}</p>
      {:else if explorerMoves.length === 0 && !explorerLoading}
        <p class="moves-empty">Нет данных</p>
      {:else}
        <div class="moves-list">
          {#each explorerRows as m (m.uci)}
            <button
              type="button"
              class={['move-row', m.child && 'covered']}
              onclick={() => handleExplorerMoveClick(m, m.child)}
              onmouseenter={() => handleMoveHover(m)}
              onmouseleave={() => handleMoveHover(null)}
            >
              <span class="move-san">{m.san}</span>
              <span class="move-freq">{Math.round(m.frequency_pct)}%</span>
              <span class="move-count">{formatGameCount(m.count)}</span>

              <div
                class="wdl-bar"
                title={`Белые ${m.wdl.whitePct.toFixed(1)}% · Ничьи ${m.wdl.drawPct.toFixed(1)}% · Чёрные ${m.wdl.blackPct.toFixed(1)}%`}
              >
                <span class="wdl-white" style:width={`${m.wdl.whitePct}%`}>
                  {#if m.wdl.whitePct >= 14}
                    {Math.round(m.wdl.whitePct)}%
                  {/if}
                </span>
                <span class="wdl-draw" style:width={`${m.wdl.drawPct}%`}>
                  {#if m.wdl.drawPct >= 16}
                    {Math.round(m.wdl.drawPct)}%
                  {/if}
                </span>
                <span class="wdl-black" style:width={`${m.wdl.blackPct}%`}>
                  {#if m.wdl.blackPct >= 14}
                    {Math.round(m.wdl.blackPct)}%
                  {/if}
                </span>
              </div>

              <!-- Задел под оценку Stockfish: появится, когда заполним m.eval -->
              {#if m.eval?.label}
                <span
                  class={[
                    'move-eval',
                    (m.eval.label === '?' || m.eval.label === '??') && 'bad',
                    (m.eval.label === '!' || m.eval.label === '!?') && 'good',
                  ]}
                  title="Оценка движка"
                >
                  {m.eval.label}
                </span>
              {:else if m.eval?.mate != null}
                <span class="move-eval">#{m.eval.mate}</span>
              {:else if m.eval?.cp != null}
                <span class="move-eval">
                  {m.eval.cp > 0 ? '+' : ''}{(m.eval.cp / 100).toFixed(1)}
                </span>
              {/if}

              <span
                class={['move-status', m.child ? 'covered' : 'gap']}
                title={m.child ? 'Есть в репертуаре' : 'Нет в репертуаре'}
              >
                {m.child ? '✓' : ''}
              </span>
            </button>
          {/each}
        </div>
      {/if}
    </aside>
  </div>
</div>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    padding: 0;
    height: 100%;
  }

  .editor {
    height: 100%;
    max-height: 100vh;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    box-sizing: border-box;
    color: #e0e0e0;
    background: #0f0f1e;
  }

  .editor *,
  .editor *::before,
  .editor *::after {
    box-sizing: border-box;
  }

  .editor-content {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: 0;
    padding: 14px;
    overflow: hidden;
  }

  .tree-panel {
    flex-shrink: 0;
    background: #1a1a2e;
    border: 1px solid #2a2a3e;
    border-radius: 12px;
    padding: 14px;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    min-height: 0;
    min-width: 0;
  }

  .panel-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
    flex-shrink: 0;
    gap: 8px;
  }

  .panel-header h3 {
    margin: 0;
    color: #e0e0e0;
    font-size: 15px;
    white-space: nowrap;
  }

  /* Название репертуара внутри дерева */
  .tree-repertoire {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 10px;
    margin-bottom: 10px;
    background: #131324;
    border: 1px solid #2a2a3e;
    border-radius: 8px;
    font-size: 12px;
    flex-shrink: 0;
    min-width: 0;
  }

  .rep-name {
    color: #cfd8ff;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }

  .btn-small {
    padding: 6px 12px;
    background: #0f3460;
    color: #fff;
    border: 1px solid #1f4e8c;
    border-radius: 6px;
    cursor: pointer;
    font-size: 12px;
    font-family: inherit;
    line-height: 1.2;
    transition: background 0.15s;
  }

  .btn-small:hover {
    background: #154880;
  }

  .empty {
    color: #666;
    text-align: center;
    font-style: italic;
    margin-top: 40px;
  }

  /* Вертикальный разделитель */
  .split-divider {
    width: 12px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: col-resize;
    user-select: none;
    touch-action: none;
    color: #2a2a3e;
  }

  .divider-grip {
    width: 4px;
    height: 44px;
    border-radius: 2px;
    background: #2a2a3e;
    transition: background 0.15s, height 0.15s;
  }

  .split-divider:hover .divider-grip,
  .split-divider.active .divider-grip,
  .split-divider:focus-visible .divider-grip {
    background: #3d7eff;
    height: 72px;
  }

  .split-divider:focus-visible {
    outline: none;
  }

  .board-panel {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    min-width: 0;
    min-height: 0;
    overflow: auto;
    padding: 6px 28px 28px 6px;
  }

  .board-controls {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-shrink: 0;
  }

  .size-badge {
    font-size: 12px;
    color: #8a8aa0;
    font-variant-numeric: tabular-nums;
  }

  .board-frame {
    position: relative;
    flex-shrink: 0;
  }

  .board-wrapper {
    border: 2px solid #2a2a3e;
    border-radius: 8px;
    overflow: hidden;
    background: #111;
  }

  .resize-handle {
    position: absolute;
    right: -20px;
    bottom: -20px;
    width: 24px;
    height: 24px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #6a6a85;
    cursor: nwse-resize;
    user-select: none;
    touch-action: none;
    border-radius: 6px;
    transition: color 0.15s, background 0.15s;
  }

  .resize-handle:hover,
  .resize-handle.active,
  .resize-handle:focus-visible {
    color: #9bb7ff;
    background: rgba(61, 126, 255, 0.14);
    outline: none;
  }

  .move-info {
    padding: 12px 16px;
    background: #1a1a2e;
    border: 1px solid #2a2a3e;
    border-radius: 8px;
    max-width: 600px;
    width: 100%;
    flex-shrink: 0;
  }

  .move-info p {
    margin: 6px 0;
    color: #ccc;
    font-size: 14px;
  }

  .comment {
    font-style: italic;
    color: #aaa !important;
  }

  .tree-container {
    flex: 1;
    overflow: auto;          /* было overflow-y: auto; overflow-x: hidden */
    padding-right: 6px;
    padding-bottom: 6px;
    min-height: 0;
  }

  .tree-container::-webkit-scrollbar {
    width: 8px;
    height: 8px;
  }

  .tree-container::-webkit-scrollbar-corner {
    background: #0f0f1e;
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

  .eval-badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 8px;
    background: #1a1a2e;
    border: 1px solid #2a2a3e;
    border-radius: 6px;
    font-size: 12px;
    color: #9bb7ff;
    font-variant-numeric: tabular-nums;
    min-width: 64px;
    justify-content: center;
  }

  .eval-badge.loading {
    color: #6c7085;
  }

  .tree-filters {
    flex-shrink: 0;
    background: #131324;
    border: 1px solid #2a2a3e;
    border-radius: 8px;
    padding: 8px 10px;
    margin-bottom: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .filter-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .filter-label {
    flex-shrink: 0;
    width: 62px;
    font-size: 12px;
    color: #8a8aa0;
  }

  .speed-chips {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
    flex: 1;
  }

  .chip {
    padding: 3px 8px;
    font-size: 11px;
    border-radius: 4px;
    border: 1px solid #2a2a3e;
    background: transparent;
    color: #6c7085;
    cursor: pointer;
    font-family: inherit;
    transition: border-color 0.15s, color 0.15s, background 0.15s;
  }

  .chip:hover {
    border-color: #3d7eff;
    color: #9bb7ff;
  }

  .chip.active {
    background: #17345c;
    border-color: #2d5f9e;
    color: #e6eeff;
  }

  .rating-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: 1;
    min-width: 0;
  }

  .rating-row input {
    flex: 1;
    min-width: 0;
    padding: 3px 6px;
    background: #0f0f1e;
    border: 1px solid #2a2a3e;
    border-radius: 4px;
    color: #e0e0e0;
    font-size: 12px;
    font-family: inherit;
  }

  .rating-dash {
    color: #6c7085;
    font-size: 12px;
  }

  .freq-select {
    flex: 1;
    min-width: 0;
    padding: 4px 6px;
    background: #0f0f1e;
    border: 1px solid #2a2a3e;
    border-radius: 4px;
    color: #e0e0e0;
    font-size: 12px;
    font-family: inherit;
  }

  .rep-name-input {
  flex: 1;
  min-width: 0;
  padding: 2px 6px;
  background: #0f0f1e;
  border: 1px solid #2a2a3e;
  border-radius: 4px;
  color: #e0e0e0;
  font-size: 12px;
  font-family: inherit;
}

.icon-btn {
  flex-shrink: 0;
  background: transparent;
  border: none;
  cursor: pointer;
  color: #8a8aa0;
  padding: 2px 4px;
  border-radius: 4px;
  font-size: 12px;
}

.icon-btn:hover {
  background: #2a2a3e;
  color: #cfd8ff;
}

.rep-color-btn {
  flex-shrink: 0;
  background: transparent;
  border: 1px solid #2a2a3e;
  border-radius: 4px;
  color: #8a8aa0;
  padding: 2px 6px;
  cursor: pointer;
  font-size: 11px;
  font-family: inherit;
}

.rep-color-btn:hover {
  border-color: #3d7eff;
  color: #cfd8ff;
}

.moves-panel {
  width: 280px;
  flex-shrink: 0;
  background: #1a1a2e;
  border: 1px solid #2a2a3e;
  border-radius: 12px;
  padding: 14px;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  min-height: 0;
  margin-left: 12px;
}

.moves-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 8px;
  flex-shrink: 0;
}

.moves-header h3 {
  margin: 0;
  font-size: 15px;
  color: #e0e0e0;
}

.moves-loading {
  font-size: 12px;
  color: #6c7085;
}

.moves-list {
  flex: 1;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-height: 0;
}

.move-row:hover {
  background: #20203a;
}

.move-row.covered {
  border-color: #2d5f9e;
}

.move-san {
  flex: 1;
  font-weight: 600;
  color: #cfd8ff;
}

.move-freq {
  font-size: 11px;
  color: #6c7085;
  font-variant-numeric: tabular-nums;
}

.move-status {
  font-size: 12px;
  width: 12px;
  text-align: center;
}

.move-status.covered {
  color: #7fd67f;
}

.move-status.gap {
  color: #ff8a9a;
}

.moves-error {
  color: #ff8a9a;
  font-size: 12px;
}

.moves-empty {
  color: #666;
  font-style: italic;
  font-size: 13px;
}

.wdl-white {
  background: #e8e0d0;
}

.wdl-draw {
  background: #8a8aa0;
}

.wdl-black {
  background: #3a3a4a;
}

.moves-panel {
  width: 340px;
  flex-shrink: 0;
  background: #1a1a2e;
  border: 1px solid #2a2a3e;
  border-radius: 12px;
  padding: 14px;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  min-height: 0;
  margin-left: 12px;
}

.moves-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 10px;
  flex-shrink: 0;
}

.moves-header h3 {
  margin: 0;
  font-size: 15px;
  color: #e0e0e0;
}

.moves-loading {
  font-size: 12px;
  color: #6c7085;
}

.moves-list {
  flex: 1;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-height: 0;
}

.move-row {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 6px;
  background: transparent;
  border: 1px solid transparent;
  border-radius: 6px;
  cursor: pointer;
  color: #cfd8ff;
  font-size: 13px;
  text-align: left;
  font-family: inherit;
  transition: background 0.12s, border-color 0.12s;
}

.move-row:hover {
  background: #20203a;
}

.move-row.covered {
  border-color: rgba(45, 95, 158, 0.7);
  background: rgba(23, 52, 92, 0.25);
}

.move-san {
  width: 44px;
  flex-shrink: 0;
  font-weight: 600;
  color: #e6eeff;
}

.move-freq {
  width: 34px;
  flex-shrink: 0;
  text-align: right;
  font-size: 12px;
  color: #a0a6ba;
  font-variant-numeric: tabular-nums;
}

.move-count {
  width: 64px;
  flex-shrink: 0;
  text-align: right;
  font-size: 11px;
  color: #6c7085;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.wdl-bar {
  flex: 1;
  min-width: 92px;
  height: 20px;
  border-radius: 10px;
  overflow: hidden;
  display: flex;
  background: #2b2b36;
  border: 1px solid #3a3a48;
  font-size: 11px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  line-height: 1;
}

.wdl-white,
.wdl-draw,
.wdl-black {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  overflow: hidden;
  white-space: nowrap;
}

.wdl-white {
  background: #e6e6e6;
  color: #151515;
}

.wdl-draw {
  background: #75757f;
  color: #fff;
}

.wdl-black {
  background: #2f2f38;
  color: #f0f0f0;
}

.move-eval {
  flex-shrink: 0;
  min-width: 34px;
  text-align: right;
  font-size: 11px;
  color: #9bb7ff;
  font-variant-numeric: tabular-nums;
}

.move-eval.good {
  color: #7fd67f;
  font-weight: 700;
}

.move-eval.bad {
  color: #ff8a9a;
  font-weight: 700;
}

.move-status {
  width: 14px;
  flex-shrink: 0;
  text-align: center;
  font-size: 12px;
}

.move-status.covered {
  color: #7fd67f;
}

.moves-error {
  color: #ff8a9a;
  font-size: 12px;
}

.moves-empty {
  color: #666;
  font-style: italic;
  font-size: 13px;
}
</style>