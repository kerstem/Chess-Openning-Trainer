<script lang="ts">
  import { onMount } from 'svelte';
  import { start, cancel, onUrl } from '@fabianlars/tauri-plugin-oauth';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { ask } from '@tauri-apps/plugin-dialog';
  import { exchangeLichessCode, getUsers, deleteUser } from '$lib/api/tauri';
  import type { User } from '$lib/api/tauri';
  import {
    currentUser,
    users,
    currentScreen,
    currentRepertoire,
  } from '$lib/stores/app';

  let loggingIn = $state(false);
  let error = $state<string | null>(null);
  let deletingId = $state<number | null>(null);

  onMount(async () => {
    try {
      const list = await getUsers();
      users.set(list);
    } catch (e) {
      console.error(e);
    }
  });

  function base64UrlEncode(buffer: ArrayBuffer): string {
    const bytes = new Uint8Array(buffer);
    let binary = '';
    for (let i = 0; i < bytes.length; i++) {
      binary += String.fromCharCode(bytes[i]);
    }
    return btoa(binary)
      .replace(/\+/g, '-')
      .replace(/\//g, '_')
      .replace(/=+$/, '');
  }

  function randomString(length = 64): string {
    const array = new Uint8Array(length);
    crypto.getRandomValues(array);
    return base64UrlEncode(array.buffer);
  }

  async function sha256Challenge(verifier: string): Promise<string> {
    const encoder = new TextEncoder();
    const data = encoder.encode(verifier);
    const hash = await crypto.subtle.digest('SHA-256', data);
    return base64UrlEncode(hash);
  }

  async function loginWithLichess() {
    loggingIn = true;
    error = null;

    let port: number | null = null;
    try {
      port = await start();
      const redirectUri = `http://127.0.0.1:${port}`;

      const codeVerifier = randomString(64);
      const codeChallenge = await sha256Challenge(codeVerifier);
      const state = randomString(16);

      const authUrl = new URL('https://lichess.org/oauth');
      authUrl.searchParams.set('response_type', 'code');
      authUrl.searchParams.set('client_id', 'chess-opening-trainer');
      authUrl.searchParams.set('redirect_uri', redirectUri);
      authUrl.searchParams.set('scope', '');
      authUrl.searchParams.set('code_challenge', codeChallenge);
      authUrl.searchParams.set('code_challenge_method', 'S256');
      authUrl.searchParams.set('state', state);

      const codePromise = new Promise<string>((resolve, reject) => {
        onUrl((url: string) => {
          try {
            const parsed = new URL(url);
            const code = parsed.searchParams.get('code');
            const returnedState = parsed.searchParams.get('state');

            if (returnedState !== state) {
              reject(new Error('Неверный state в OAuth-ответе'));
              return;
            }
            if (!code) {
              reject(new Error('В URL нет параметра code'));
              return;
            }
            resolve(code);
          } catch (e) {
            reject(e);
          }
        });
      });

      await openUrl(authUrl.toString());
      const code = await codePromise;

      const user = await exchangeLichessCode(code, codeVerifier, redirectUri);

      const list = await getUsers();
      users.set(list);
      currentUser.set(user);
      currentRepertoire.set(null);
      currentScreen.set('repertoires');
    } catch (e) {
      console.error(e);
      error = `Ошибка входа: ${e}`;
    } finally {
      if (port !== null) {
        await cancel(port).catch(() => {});
      }
      loggingIn = false;
    }
  }

  function selectUser(user: User) {
    currentUser.set(user);
    currentRepertoire.set(null);
    currentScreen.set('repertoires');
  }

  async function handleDeleteUser(user: User) {
    if (deletingId !== null) return;
    const confirmed = await ask(
      `Удалить профиль «${user.name}»? Все его репертуары тоже будут удалены.`,
      { title: 'Удаление профиля', kind: 'warning' }
    );
    if (!confirmed) return;

    deletingId = user.id;
    try {
      await deleteUser(user.id);
      const list = await getUsers();
      users.set(list);

      if ($currentUser?.id === user.id) {
        currentUser.set(null);
        currentRepertoire.set(null);
      }
    } catch (e) {
      console.error(e);
      error = `Ошибка удаления: ${e}`;
    } finally {
      deletingId = null;
    }
  }
</script>

<div class="home">
  <h1>♞ Chess Opening Trainer</h1>
  <p class="subtitle">Войди через Lichess, чтобы создать профиль и получить доступ к репертуарам</p>

  <button class="login-btn" onclick={loginWithLichess} disabled={loggingIn}>
    {loggingIn ? 'Вход через Lichess…' : 'Войти через Lichess'}
  </button>

  {#if error}
    <p class="error">{error}</p>
  {/if}

  {#if $users.length > 0}
    <h3>Сохранённые профили</h3>
    <div class="user-list">
      {#each $users as user (user.id)}
        <div class="user-card-wrapper">
          <button class="user-card" onclick={() => selectUser(user)}>
            <span class="user-name">{user.name}</span>
            {#if user.rating_blitz}
              <span class="user-rating">⚡ {user.rating_blitz}</span>
            {/if}
          </button>
          <button
            class="delete-user-btn"
            onclick={() => handleDeleteUser(user)}
            disabled={deletingId === user.id}
            title="Удалить профиль"
          >
            {deletingId === user.id ? '…' : '✕'}
          </button>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .home {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 100vh;
    padding: 20px;
    background: #0f0f1e;
    color: #e0e0e0;
    text-align: center;
  }
  h1 { margin: 0 0 8px; font-size: 32px; }
  .subtitle { color: #8a8aa0; margin-bottom: 24px; max-width: 400px; }
  .login-btn {
    padding: 12px 24px;
    font-size: 16px;
    background: #0f3460;
    color: #fff;
    border: 1px solid #1f4e8c;
    border-radius: 8px;
    cursor: pointer;
    transition: background 0.15s;
  }
  .login-btn:hover:not(:disabled) { background: #154880; }
  .login-btn:disabled { opacity: 0.6; cursor: default; }
  .error { color: #ff8a9a; margin-top: 12px; }

  .user-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-top: 24px;
    width: 100%;
    max-width: 340px;
  }

  .user-card-wrapper {
    display: flex;
    align-items: stretch;
    gap: 6px;
  }

  .user-card {
    flex: 1;
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 10px 14px;
    background: #1a1a2e;
    border: 1px solid #2a2a3e;
    border-radius: 8px;
    color: #e0e0e0;
    cursor: pointer;
    font-family: inherit;
    font-size: 14px;
    text-align: left;
  }
  .user-card:hover { border-color: #3d7eff; }
  .user-rating { color: #9bb7ff; font-size: 12px; }

  .delete-user-btn {
    flex-shrink: 0;
    width: 36px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: #1a1a2e;
    border: 1px solid #2a2a3e;
    border-radius: 8px;
    color: #8a8aa0;
    cursor: pointer;
    font-size: 14px;
    font-family: inherit;
    transition: border-color 0.15s, color 0.15s, background 0.15s;
  }
  .delete-user-btn:hover:not(:disabled) {
    border-color: #7a3a4a;
    color: #ff8a9a;
    background: #2a1a22;
  }
  .delete-user-btn:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>