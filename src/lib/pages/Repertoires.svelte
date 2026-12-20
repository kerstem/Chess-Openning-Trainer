<!-- src/lib/pages/Repertoires.svelte -->

<script lang="ts">
    import { onMount } from 'svelte';
    import { currentUser, repertoires, currentScreen, currentRepertoire } from '$lib/stores/app';
    import { getRepertoires, createRepertoire, deleteRepertoire } from '$lib/api/tauri';
    import type { Repertoire } from '$lib/api/tauri';

    let showCreateForm = $state(false);
    let newName = $state('');
    let newColor = $state('white');
    let newTimeControl = $state('blitz');
    let newRatingMin = $state(1000);
    let newRatingMax = $state(2500);
    let newMinFrequency = $state(0.01);

    onMount(async () => {
        if ($currentUser) {
            await loadRepertoires();
        }
    });

    async function loadRepertoires() {
        if (!$currentUser) return;
        repertoires.set(await getRepertoires($currentUser.id));
    }

    async function handleCreate() {
        if (!$currentUser || !newName.trim()) return;
        
        await createRepertoire({
            userId: $currentUser.id,
            name: newName.trim(),
            color: newColor,
            timeControl: newTimeControl,
            ratingMin: newRatingMin,
            ratingMax: newRatingMax,
            minFrequency: newMinFrequency,
        });
        
        newName = '';
        showCreateForm = false;
        await loadRepertoires();
    }

    async function handleDelete(rep: Repertoire) {
        if (confirm(`Удалить репертуар "${rep.name}"?`)) {
            await deleteRepertoire(rep.id);
            await loadRepertoires();
        }
    }

    // НОВАЯ ФУНКЦИЯ: переход в редактор
    function handleEdit(rep: Repertoire) {
        currentRepertoire.set(rep);
        currentScreen.set('editor');
    }

    function getColorLabel(color: string): string {
        return color === 'white' ? '⬜ Белые' : '⬛ Чёрные';
    }

    function getTimeControlLabel(tc: string | null): string {
        const labels: Record<string, string> = {
            bullet: '⚡ Буллет',
            blitz: '🔥 Блиц',
            rapid: '⏱ Рапид',
            classical: '🕐 Классика',
        };
        return tc ? labels[tc] || tc : '📋 Все';
    }
</script>

<div class="repertoires">
    <div class="header">
        <h2>Мои репертуары</h2>
        <button onclick={() => showCreateForm = !showCreateForm} class="btn-create">
            {showCreateForm ? '✕ Отмена' : '+ Новый репертуар'}
        </button>
    </div>

    {#if showCreateForm}
        <div class="create-form">
            <input type="text" bind:value={newName} placeholder="Название (например, 'Блиц белые')" />
            
            <div class="form-row">
                <label>
                    Цвет:
                    <select bind:value={newColor}>
                        <option value="white">Белые</option>
                        <option value="black">Чёрные</option>
                    </select>
                </label>
                
                <label>
                    Контроль:
                    <select bind:value={newTimeControl}>
                        <option value="bullet">Буллет</option>
                        <option value="blitz">Блиц</option>
                        <option value="rapid">Рапид</option>
                        <option value="classical">Классика</option>
                    </select>
                </label>
            </div>

            <div class="form-row">
                <label>
                    Рейтинг от:
                    <input type="number" bind:value={newRatingMin} min="0" max="3000" />
                </label>
                <label>
                    Рейтинг до:
                    <input type="number" bind:value={newRatingMax} min="0" max="3000" />
                </label>
                <label>
                    Мин. частота:
                    <input type="number" bind:value={newMinFrequency} min="0.001" max="1" step="0.01" />
                </label>
            </div>

            <button onclick={handleCreate} class="btn-submit">Создать</button>
        </div>
    {/if}

    <div class="rep-list">
        {#each $repertoires as rep}
            <div class="rep-card">
                <div class="rep-info">
                    <span class="rep-name">{rep.name}</span>
                    <span class="rep-meta">
                        {getColorLabel(rep.color)} · {getTimeControlLabel(rep.time_control)}
                    </span>
                    <span class="rep-meta">
                        Рейтинг: {rep.rating_min}-{rep.rating_max} · Частота: {(rep.min_frequency * 100).toFixed(1)}%
                    </span>
                </div>
                <div class="rep-actions">
                    <button onclick={() => handleEdit(rep)} class="btn-edit" title="Редактировать">✏️</button>
                    <button onclick={() => handleDelete(rep)} class="btn-delete" title="Удалить">🗑</button>
                </div>
            </div>
        {:else}
            <p class="empty">Нет репертуаров. Создай первый!</p>
        {/each}
    </div>
</div>

<style>
    .repertoires {
        max-width: 700px;
        margin: 0 auto;
        padding: 24px;
    }

    .header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        margin-bottom: 24px;
    }

    h2 {
        color: #e0e0e0;
    }

    .btn-create {
        padding: 8px 16px;
        background: #e94560;
        color: #fff;
        border: none;
        border-radius: 8px;
        cursor: pointer;
        font-weight: 600;
    }

    .create-form {
        background: #1a1a2e;
        border-radius: 12px;
        padding: 20px;
        margin-bottom: 24px;
        display: flex;
        flex-direction: column;
        gap: 12px;
    }

    .create-form input[type="text"] {
        padding: 10px;
        border-radius: 6px;
        border: 1px solid #333;
        background: #0a0a1a;
        color: #eee;
        font-size: 14px;
    }

    .form-row {
        display: flex;
        gap: 16px;
    }

    .form-row label {
        display: flex;
        align-items: center;
        gap: 8px;
        color: #aaa;
        font-size: 13px;
    }

    .form-row select,
    .form-row input[type="number"] {
        padding: 6px 10px;
        border-radius: 6px;
        border: 1px solid #333;
        background: #0a0a1a;
        color: #eee;
    }

    .btn-submit {
        padding: 10px;
        background: #0f3460;
        color: #fff;
        border: none;
        border-radius: 8px;
        cursor: pointer;
        font-weight: 600;
    }

    .rep-list {
        display: flex;
        flex-direction: column;
        gap: 12px;
        margin-bottom: 32px;
        max-width: 100%;
    }

    .rep-card {
        display: flex;
        justify-content: space-between;
        align-items: center;
        background: #1a1a2e;
        border-radius: 12px;
        padding: 16px;
        flex-wrap: wrap;
    }

    .rep-info {
        display: flex;
        flex-direction: column;
        gap: 4px;
    }

    .rep-name {
        font-size: 16px;
        font-weight: 600;
        color: #eee;
    }

    .rep-meta {
        font-size: 12px;
        color: #888;
    }

    .rep-actions {
        display: flex;
        gap: 8px;
        align-items: center;
    }

    .btn-edit,
    .btn-delete {
        background: transparent;
        border: none;
        cursor: pointer;
        font-size: 16px;
        opacity: 0.5;
        transition: opacity 0.2s;
    }

    .btn-edit:hover,
    .btn-delete:hover {
        opacity: 1;
    }

    .empty {
        color: #666;
        text-align: center;
        font-style: italic;
    }
</style>