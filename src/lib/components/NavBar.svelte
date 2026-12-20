<!-- src/lib/components/NavBar.svelte -->

<script lang="ts">
    import { currentScreen, currentUser, type Screen } from '$lib/stores/app';

    const navItems: { id: Screen; label: string; icon: string }[] = [
        { id: 'home', label: 'Главная', icon: '🏠' },
        { id: 'repertoires', label: 'Репертуары', icon: '📚' },
        { id: 'editor', label: 'Редактор', icon: '✏️' },
        { id: 'training', label: 'Тренировка', icon: '🎯' },
        { id: 'analysis', label: 'Анализ игр', icon: '📊' },
        { id: 'settings', label: 'Настройки', icon: '⚙️' },
    ];
</script>

<nav class="navbar">
    <div class="nav-brand">
        ♞ Chess Trainer
    </div>
    
    <div class="nav-items">
        {#each navItems as item}
            <button 
                class="nav-item {$currentScreen === item.id ? 'active' : ''}"
                onclick={() => currentScreen.set(item.id)}
            >
                <span class="icon">{item.icon}</span>
                <span class="label">{item.label}</span>
            </button>
        {/each}
    </div>

    {#if $currentUser}
        <div class="nav-user">
            <span class="user-name">{$currentUser.name}</span>
            {#if $currentUser.lichess_username}
                <span class="lichess-badge">♟ {$currentUser.lichess_username}</span>
            {/if}
        </div>
    {/if}
</nav>

<style>
    .navbar {
        display: flex;
        align-items: center;
        padding: 0 16px;
        height: 48px;
        background: #1a1a2e;
        color: #eee;
        gap: 16px;
        flex-wrap: nowrap;       /* было wrap */
        flex-shrink: 0;          /* не сжимается */
        overflow-x: auto;        /* при узком окне — горизонтальный скролл */
    }

    .nav-brand {
        font-size: 18px;
        font-weight: bold;
        white-space: nowrap;
    }

    .nav-items {
        display: flex;
        gap: 4px;
        flex: 1;
        flex-wrap: nowrap;       /* было wrap */
    }

    .nav-item .label {
        display: inline;
    }

    .nav-item {
        display: flex;
        align-items: center;
        gap: 6px;
        padding: 8px 12px;
        border: none;
        background: transparent;
        color: #aaa;
        cursor: pointer;
        border-radius: 6px;
        font-size: 13px;
        transition: all 0.2s;
    }
    
    @media (max-width: 800px) {
        .nav-item .label {
            display: none;
        }
        .nav-brand {
            font-size: 14px;
        }
    }

    .nav-item:hover {
        background: #16213e;
        color: #fff;
    }

    .nav-item.active {
        background: #0f3460;
        color: #fff;
    }

    .nav-user {
        display: flex;
        align-items: center;
        gap: 8px;
        font-size: 13px;
    }

    .lichess-badge {
        background: #0f3460;
        padding: 2px 8px;
        border-radius: 4px;
        font-size: 11px;
    }
</style>