<script lang="ts">
    import {convertFileSrc, invoke} from "@tauri-apps/api/core";

    // NEW: the shape of ReadProgress in Rust. TypeScript can't see your Rust
    // code, so if you rename a field there, change it here too.
    type ReadProgress = { page: number; total: number };

    // What's typed in the box. It can change while you're reading.
    let chapterId = $state("a54c491c-8e4c-4e97-8873-5b79e59da210");
    // NEW: the chapter that's really open. Progress is saved under this one.
    let openedId = $state("");

    let pages = $state<string[]>([]);
    let page = $state(0);
    let error = $state("");
    let loading = $state(false);

    // NEW: the save that's waiting to happen, if there is one. It isn't
    // $state because nothing on screen depends on it.
    let saveTimer: ReturnType<typeof setTimeout> | undefined;

    const button =
        "rounded-lg border border-zinc-700 bg-zinc-800 px-4 py-2 hover:bg-zinc-700 disabled:cursor-not-allowed disabled:opacity-50";

    async function openChapter(event: SubmitEvent) {
        event.preventDefault();

        if (document.activeElement instanceof HTMLElement) {
            document.activeElement.blur();
        }

        // NEW: copy the ID now, so typing during the download can't change
        // which chapter this is. trim() drops spaces from pasting.
        const id = chapterId.trim();

        loading = true;
        error = "";
        pages = [];
        page = 0;

        try {
            // CHANGED: hold the paths here instead of in `pages`, because
            // filling `pages` is what puts the image on screen.
            const paths = await invoke<string[]>("download_chapter", {chapterId: id});
            const progress = await loadProgress(id);

            openedId = id;

            // CHANGED: `?.` gives undefined when progress is null, instead of
            // crashing. A different total means the chapter changed.
            page = progress?.total === paths.length ? progress.page : 0;

            // Last, so the first image shown is already the right page.
            pages = paths;
        } catch (e) {
            // Your Err(String) from Rust arrives here.
            error = String(e);
        } finally {
            loading = false;
        }
    }

    // NEW: has its own try/catch, so a failure here means "no progress"
    // and the chapter still opens.
    async function loadProgress(id: string): Promise<ReadProgress | null> {
        try {
            return await invoke<ReadProgress | null>("load_progress", {chapterId: id});
        } catch (e) {
            console.error("Couldn't load progress:", e);
            return null;
        }
    }

    // NEW: saves one second after the last page turn.
    function saveSoon() {
        // Copy these now. By the time the timer fires, you could be
        // in a different chapter.
        const id = openedId;
        const progress: ReadProgress = {page, total: pages.length};

        // Cancel the save that was waiting, then start a new wait.
        clearTimeout(saveTimer);
        saveTimer = setTimeout(async () => {
            try {
                await invoke("save_progress", {chapterId: id, progress});
            } catch (e) {
                console.error("Couldn't save progress:", e);
            }
        }, 1000);
    }

    function nextPage() {
        if (page >= pages.length - 1) return;

        page++;
        saveSoon(); // NEW
    }

    function previousPage() {
        if (page <= 0) return;

        page--;
        saveSoon(); // NEW
    }

    function handleKey(event: KeyboardEvent) {
        if (event.target instanceof HTMLInputElement) return;

        switch (event.key) {
            case "ArrowLeft":
                previousPage();
                break;
            case "ArrowRight":
                nextPage();
                break;
        }
    }
</script>

<svelte:window onkeydown={handleKey}/>

<main class="mx-auto flex min-h-screen max-w-3xl flex-col gap-4 p-6">
    <h1 class="text-2xl font-bold">Sabiyomi</h1>
    <a href="/search">Search</a>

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
            <button class={button} disabled={page <= 0} onclick={previousPage}>
                Previous
            </button>
            <p>{page + 1} / {pages.length}</p>
            <button class={button} disabled={page >= pages.length - 1} onclick={nextPage}>
                Next
            </button>
        </div>
    {/if}
</main>