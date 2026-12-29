<script lang="ts">
    import {invoke} from "@tauri-apps/api/core";

    let chapterId = $state("a54c491c-8e4c-4e97-8873-5b79e59da210");
    let pages = $state<string[]>([]);
    let error = $state("");
    let loading = $state(false);

    async function openChapter(event: SubmitEvent) {
        event.preventDefault();
        loading = true;
        error = "";
        pages = [];

        try {
            pages = await invoke<string[]>("download_chapter", {chapterId});
        } catch (e) {
            // Your Err(String) from Rust arrives here.
            error = String(e);
        } finally {
            loading = false;
        }
    }
</script>

<main>
    <h1>Sabiyomi</h1>

    <form onsubmit={openChapter}>
        <input aria-label="Chapter ID" bind:value={chapterId}/>
        <button disabled={loading} type="submit">
            {loading ? "Loading..." : "Open"}
        </button>
    </form>

    {#if error}
        <p class="error">{error}</p>
    {/if}

    <ol>
        {#each pages as page (page)}
            <li>{page}</li>
        {/each}
    </ol>
</main>

<style>
    :global(body) {
        margin: 0;
        font-family: system-ui, sans-serif;
        color: #f6f6f6;
        background: #1b1b1f;
    }

    main {
        max-width: 48rem;
        margin: 0 auto;
        padding: 2rem;
    }

    form {
        display: flex;
        gap: 0.5rem;
    }

    input {
        flex: 1;
    }

    input,
    button {
        padding: 0.6rem 1rem;
        font: inherit;
        color: inherit;
        background: #2a2a30;
        border: 1px solid #44444c;
        border-radius: 8px;
    }

    .error {
        color: #ff8a8a;
    }
</style>