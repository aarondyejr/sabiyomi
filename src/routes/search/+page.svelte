<script lang="ts">
    import {invoke} from "@tauri-apps/api/core";

    type MangaSummary = { id: string; title: string };

    let title = $state("");
    let results = $state<MangaSummary[]>([]);
    let error = $state("");

    async function search(event: SubmitEvent) {
        event.preventDefault();
        error = "";

        try {
            results = await invoke<MangaSummary[]>("search_manga", {title, limit: 20});
        } catch (e) {
            error = String(e);
        }
    }
</script>

<a href="/">Reader</a>

<form onsubmit={search}>
    <input aria-label="Title" bind:value={title}/>
    <button type="submit">Search</button>
</form>

{#if error}<p>{error}</p>{/if}

<ul>
    {#each results as manga (manga.id)}
        <li>{manga.title} ({manga.id})</li>
    {/each}
</ul>