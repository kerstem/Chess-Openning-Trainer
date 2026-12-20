<!-- src/routes/+layout.svelte -->

<script lang="ts">
    import { currentScreen, currentUser } from '$lib/stores/app';
    import NavBar from '$lib/components/NavBar.svelte';
    import '../app.css';
    
    let { children } = $props();
</script>

<div class="app">
    {#if $currentUser}
        <NavBar />
    {/if}

    <main class="content">
        {@render children()}
    </main>
</div>

<style>
    .app {
        height: 100vh;          /* было min-height */
        display: flex;
        flex-direction: column;
        overflow: hidden;       /* страница не скроллится целиком */
    }

    .content {
        flex: 1;
        padding: 20px;
        overflow: auto;         /* скроллится только контент */
        min-height: 0;
    }
</style>