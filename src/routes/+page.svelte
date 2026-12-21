<!-- src/routes/+page.svelte -->

<script lang="ts">
    import { currentScreen, currentUser, currentRepertoire } from '$lib/stores/app';
    import Home from '$lib/pages/Home.svelte';
    import Repertoires from '$lib/pages/Repertoires.svelte';
    import Editor from '$lib/pages/Editor.svelte';
    import Settings from '$lib/pages/Settings.svelte';
</script>

{#if $currentScreen === 'home'}
    <Home />
{:else if $currentScreen === 'repertoires'}
    <Repertoires />
{:else if $currentScreen === 'editor'}
    {#if $currentRepertoire}
        <Editor />
    {:else}
        <div class="placeholder">✏️ Выбери репертуар для редактирования</div>
    {/if}
{:else if $currentScreen === 'training'}
    <div class="placeholder">🎯 Тренировка (в разработке)</div>
{:else if $currentScreen === 'analysis'}
    <div class="placeholder">📊 Анализ игр (в разработке)</div>
{:else if $currentScreen === 'settings'}
    <Settings />
{/if}

<style>
    .placeholder {
        display: flex;
        align-items: center;
        justify-content: center;
        height: 200px;
        color: #666;
        font-size: 18px;
    }
</style>