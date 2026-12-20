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
        min-height: 100vh;
        display: flex;
        flex-direction: column;
    }

    .content {
        flex: 1;
        padding: 20px;
        overflow: auto;
        min-height: 0;
    }
</style>