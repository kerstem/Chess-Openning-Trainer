<!-- src/lib/pages/Home.svelte -->

<script lang="ts">
    import { onMount } from 'svelte';
    import { users, currentUser, currentScreen } from '$lib/stores/app';
    import { getUsers, createUser, deleteUser, linkLichess } from '$lib/api/tauri';
    import type { User } from '$lib/api/tauri';

    // Svelte 5: используем $state для реактивных переменных
    let newUserName = $state('');
    let lichessInput = $state('');
    let linkingUserId = $state<number | null>(null);

    onMount(async () => {
        await loadUsers();
    });

    async function loadUsers() {
        users.set(await getUsers());
    }

    async function handleCreateUser() {
        if (!newUserName.trim()) return;
        await createUser(newUserName.trim());
        newUserName = '';
        await loadUsers();
    }

    async function handleDeleteUser(user: User) {
        if (confirm(`Удалить пользователя "${user.name}"?`)) {
            await deleteUser(user.id);
            await loadUsers();
        }
    }

    function handleSelectUser(user: User) {
        currentUser.set(user);
        currentScreen.set('repertoires');
    }

    async function handleLinkLichess(user: User) {
        if (!lichessInput.trim()) return;
        await linkLichess(user.id, lichessInput.trim());
        lichessInput = '';
        linkingUserId = null;
        await loadUsers();
    }

    function handleKeySelect(e: KeyboardEvent, user: User) {
        if (e.key === 'Enter' || e.key === ' ') {
            handleSelectUser(user);
        }
    }

    function handleKeyDownCreate(e: KeyboardEvent) {
        if (e.key === 'Enter') {
            handleCreateUser();
        }
    }
</script>

<div class="home">
    <h1>♞ Chess Opening Trainer</h1>
    <p class="subtitle">Выбери пользователя или создай нового</p>

    <div class="users-list">
        {#each $users as user}
            <div class="user-card">
                <div 
                    class="user-info" 
                    onclick={() => handleSelectUser(user)}
                    onkeydown={(e) => handleKeySelect(e, user)}
                    role="button" 
                    tabindex="0"
                >
                    <div class="user-avatar">{user.name[0].toUpperCase()}</div>
                    <div class="user-details">
                        <span class="user-name">{user.name}</span>
                        {#if user.lichess_username}
                            <span class="lichess-link">♟ {user.lichess_username}</span>
                        {:else}
                            <span class="no-lichess">Lichess не привязан</span>
                        {/if}
                    </div>
                </div>
                
                <div class="user-actions">
                    {#if !user.lichess_username}
                        {#if linkingUserId === user.id}
                            <input 
                                type="text" 
                                bind:value={lichessInput}
                                placeholder="Ник на Lichess"
                                class="lichess-input"
                            />
                            <button onclick={() => handleLinkLichess(user)} class="btn-small">OK</button>
                            <button onclick={() => linkingUserId = null} class="btn-small">✕</button>
                        {:else}
                            <button onclick={() => linkingUserId = user.id} class="btn-link">
                                Привязать Lichess
                            </button>
                        {/if}
                    {/if}
                    <button onclick={() => handleDeleteUser(user)} class="btn-delete">🗑</button>
                </div>
            </div>
        {:else}
            <p class="empty">Нет пользователей. Создай первого!</p>
        {/each}
    </div>

    <div class="create-user">
        <input 
            type="text" 
            bind:value={newUserName}
            placeholder="Имя нового пользователя"
            onkeydown={handleKeyDownCreate}
        />
        <button onclick={handleCreateUser} class="btn-create">
            + Создать
        </button>
    </div>
</div>

<style>
    .home {
        max-width: 600px;
        margin: 0 auto;
        padding: 40px 20px;
        text-align: center;
    }

    h1 {
        color: #e0e0e0;
        margin-bottom: 8px;
    }

    .subtitle {
        color: #888;
        margin-bottom: 32px;
    }

    .users-list {
        display: flex;
        flex-direction: column;
        gap: 12px;
        margin-bottom: 32px;
        max-width: 100%;
    }

    .user-card {
        display: flex;
        align-items: center;
        justify-content: space-between;
        background: #1a1a2e;
        border-radius: 12px;
        padding: 16px;
        transition: all 0.2s;
        flex-wrap: wrap;
    }

    .user-card:hover {
        background: #16213e;
    }

    .user-info {
        display: flex;
        align-items: center;
        gap: 12px;
        cursor: pointer;
        flex: 1;
    }

    .user-avatar {
        width: 40px;
        height: 40px;
        border-radius: 50%;
        background: #0f3460;
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 18px;
        font-weight: bold;
        color: #fff;
    }

    .user-details {
        display: flex;
        flex-direction: column;
        align-items: flex-start;
        gap: 2px;
    }

    .user-name {
        font-size: 16px;
        font-weight: 600;
        color: #eee;
    }

    .lichess-link {
        font-size: 12px;
        color: #4fc3f7;
    }

    .no-lichess {
        font-size: 12px;
        color: #666;
    }

    .user-actions {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .lichess-input {
        padding: 6px 10px;
        border-radius: 6px;
        border: 1px solid #333;
        background: #0a0a1a;
        color: #eee;
        width: 140px;
    }

    .btn-link {
        padding: 6px 12px;
        background: #0f3460;
        color: #fff;
        border: none;
        border-radius: 6px;
        cursor: pointer;
        font-size: 12px;
    }

    .btn-delete {
        padding: 6px;
        background: transparent;
        border: none;
        cursor: pointer;
        font-size: 16px;
        opacity: 0.5;
    }

    .btn-delete:hover {
        opacity: 1;
    }

    .btn-small {
        padding: 4px 8px;
        background: #0f3460;
        color: #fff;
        border: none;
        border-radius: 4px;
        cursor: pointer;
    }

    .create-user {
        display: flex;
        gap: 12px;
        justify-content: center;
    }

    .create-user input {
        padding: 10px 16px;
        border-radius: 8px;
        border: 1px solid #333;
        background: #1a1a2e;
        color: #eee;
        width: 250px;
        font-size: 14px;
    }

    .btn-create {
        padding: 10px 20px;
        background: #e94560;
        color: #fff;
        border: none;
        border-radius: 8px;
        cursor: pointer;
        font-size: 14px;
        font-weight: 600;
    }

    .btn-create:hover {
        background: #c73e54;
    }

    .empty {
        color: #666;
        font-style: italic;
    }
</style>