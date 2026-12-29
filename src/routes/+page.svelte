<script lang="ts">
    import {convertFileSrc, invoke} from "@tauri-apps/api/core";

    let chapterId = $state("a54c491c-8e4c-4e97-8873-5b79e59da210");
    let pages = $state<string[]>([]);
    let error = $state("");
    let loading = $state(false);

    let page = $state(0)

    const button =
        "rounded-lg border border-zinc-700 bg-zinc-800 px-4 py-2 hover:bg-zinc-700 disabled:cursor-not-allowed disabled:opacity-50";

    async function openChapter(event: SubmitEvent) {
        event.preventDefault();
        loading = true;
        error = "";
        pages = [];
        page = 0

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

<main class="mx-auto flex min-h-screen max-w-3xl flex-col gap-4 p-6">
    <h1 class="text-2xl font-bold">Sabiyomi</h1>

    <form class="flex gap-2" onsubmit={openChapter}>
        <input
                aria-label="Chapter ID"
                bind:value={chapterId}
                class="flex-1 rounded-lg border border-zinc-700 bg-zinc-800 px-4 py-2"
        />
        <button class={button} disabled={loading} type="submit">
            {loading ? "Loading..." : "Open"}
        </button>
    </form>

    {#if error}
        <p class="text-red-400">{error}</p>
    {/if}

    {#if pages.length > 0}
        <img
                alt={`Page ${page + 1}`}
                class="mx-auto max-h-[80vh] max-w-full object-contain"
                src={convertFileSrc(pages[page])}
        />

        <div class="flex items-center justify-center gap-4">
            <button class={button} disabled={page === 0} onclick={() => page--}>
                Previous
            </button>
            <p>{page + 1} / {pages.length}</p>
            <button class={button} disabled={page >= pages.length - 1} onclick={() => page++}>
                Next
            </button>
        </div>
    {/if}
</main>