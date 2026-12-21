<script lang="ts">
  import { onMount } from 'svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import {
    getSettings,
    setSetting,
    checkStockfish,
    startEngine,
    stopEngine,
  } from '$lib/api/tauri';

  let stockfishPath = $state('');
  let hashMb = $state('256');
  let threads = $state('1');
  let depth = $state('14');
  let statusText = $state('');
  let statusOk = $state(false);
  let busy = $state(false);

  onMount(async () => {
    try {
      const s = await getSettings();
      stockfishPath = s.stockfish_path ?? '';
      hashMb = s.stockfish_hash_mb ?? '256';
      threads = s.stockfish_threads ?? '1';
      depth = s.stockfish_depth ?? '14';
    } catch (e) {
      console.error('Не удалось загрузить настройки:', e);
    }
  });

  async function pickFile() {
    const picked = await open({
      multiple: false,
      filters: [{ name: 'Stockfish', extensions: ['exe', ''] }],
    });
    if (typeof picked === 'string') {
      stockfishPath = picked;
    }
  }

  async function check() {
    if (!stockfishPath.trim()) {
      statusText = 'Укажи путь к Stockfish';
      statusOk = false;
      return;
    }
    busy = true;
    try {
      const version = await checkStockfish(stockfishPath);
      statusText = `OK: ${version}`;
      statusOk = true;
    } catch (e) {
      statusText = `Ошибка: ${e}`;
      statusOk = false;
    } finally {
      busy = false;
    }
  }

  async function apply() {
    busy = true;
    try {
      await setSetting('stockfish_path', stockfishPath);
      await setSetting('stockfish_hash_mb', hashMb);
      await setSetting('stockfish_threads', threads);
      await setSetting('stockfish_depth', depth);

      if (stockfishPath.trim()) {
        await stopEngine();
        const version = await startEngine();
        statusText = `Движок запущен: ${version}`;
        statusOk = true;
      } else {
        await stopEngine();
        statusText = 'Путь пустой — движок остановлен';
        statusOk = false;
      }
    } catch (e) {
      statusText = `Ошибка: ${e}`;
      statusOk = false;
    } finally {
      busy = false;
    }
  }
</script>

<div class="settings-page">
  <h2>Настройки</h2>

  <section class="settings-section">
    <h3>Движок Stockfish</h3>

    <div class="row">
      <label for="sf-path">Путь к Stockfish</label>
      <div class="path-row">
        <input
          id="sf-path"
          bind:value={stockfishPath}
          placeholder="C:\...\stockfish.exe"
        />
        <button onclick={pickFile} disabled={busy}>Выбрать…</button>
      </div>
    </div>

    <div class="row">
      <label for="sf-hash">Hash (МБ)</label>
      <input id="sf-hash" bind:value={hashMb} type="number" min="16" max="4096" />
    </div>

    <div class="row">
      <label for="sf-threads">Потоки</label>
      <input id="sf-threads" bind:value={threads} type="number" min="1" max="32" />
    </div>

    <div class="row">
      <label for="sf-depth">Глубина анализа</label>
      <input id="sf-depth" bind:value={depth} type="number" min="6" max="24" />
    </div>

    <div class="actions">
      <button onclick={check} disabled={busy}>Проверить</button>
      <button onclick={apply} disabled={busy}>Сохранить и запустить</button>
    </div>

    {#if statusText}
      <p class={statusOk ? 'ok' : 'err'}>{statusText}</p>
    {/if}
  </section>
</div>

<style>
  .settings-page {
    padding: 20px;
    max-width: 720px;
    color: #e0e0e0;
  }

  h2 {
    margin: 0 0 16px 0;
  }

  .settings-section {
    background: #1a1a2e;
    border: 1px solid #2a2a3e;
    border-radius: 12px;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  h3 {
    margin: 0 0 4px 0;
    font-size: 16px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .row label {
    width: 160px;
    flex-shrink: 0;
    color: #9aa0b5;
    font-size: 13px;
  }

  .row input {
    flex: 1;
    min-width: 0;
    padding: 6px 10px;
    background: #131324;
    border: 1px solid #2a2a3e;
    border-radius: 6px;
    color: #e0e0e0;
    font-family: inherit;
    font-size: 13px;
  }

  .path-row {
    display: flex;
    gap: 8px;
    flex: 1;
    min-width: 0;
  }

  .path-row input {
    flex: 1;
  }

  button {
    padding: 6px 12px;
    background: #0f3460;
    color: #fff;
    border: 1px solid #1f4e8c;
    border-radius: 6px;
    cursor: pointer;
    font-size: 13px;
    font-family: inherit;
  }

  button:hover:not(:disabled) {
    background: #154880;
  }

  button:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .actions {
    display: flex;
    gap: 8px;
    margin-top: 4px;
  }

  .ok {
    color: #7fd67f;
    margin: 4px 0 0 0;
    font-size: 13px;
  }

  .err {
    color: #ff8a9a;
    margin: 4px 0 0 0;
    font-size: 13px;
  }
</style>