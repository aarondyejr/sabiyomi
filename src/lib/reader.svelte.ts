// Everything a reader does apart from how it looks: opening chapters, turning
// pages, and remembering your place.
//
//     const reader = new Reader();
//     await reader.open(manga, chapter);
//     reader.next();
//
//     <img src={reader.src} alt={`Page ${reader.page + 1}`} />
import {convertFileSrc} from "@tauri-apps/api/core";
import {
    type ChapterSummary,
    downloadChapter,
    loadProgress,
    type MangaSummary,
    type ReadProgress,
    saveProgress,
} from "./api";

const SAVE_DELAY_MS = 1000;

export class Reader {
    /** What's open, or null. */
    manga = $state<MangaSummary | null>(null);
    chapter = $state<ChapterSummary | null>(null);
    /** The current page, counting from 0. */
    page = $state(0);
    loading = $state(false);
    error = $state<string | null>(null);

    #paths = $state<string[]>([]);

    // Getters instead of $derived fields, so their order in the file doesn't
    // The save that's waiting to happen, if any.
    #pendingSave: { timer: ReturnType<typeof setTimeout>; run: () => Promise<void> } | null = null;
    #preloaded: string | null = null;
    // Goes up with every open or close, so a slow download can tell it's outdated.
    #request = 0;

    // matter. They still update on screen, because they read $state.
    get total(): number {
        return this.#paths.length;
    }

    get isOpen(): boolean {
        return this.total > 0;
    }

    get isFirst(): boolean {
        return this.page <= 0;
    }

    get isLast(): boolean {
        return this.page >= this.total - 1;
    }

    /** The address of the current page, ready for an <img>. */
    get src(): string | null {
        return this.isOpen ? convertFileSrc(this.#paths[this.page]) : null;
    }

    /** Opens a chapter where you left off. Failures end up in `error`. */
    async open(manga: MangaSummary, chapter: ChapterSummary) {
        const request = ++this.#request;

        this.loading = true;
        this.error = null;
        this.#clear();

        try {
            // Finish saving first, in case it's this same chapter being reopened.
            await this.flush();

            const paths = await downloadChapter(manga, chapter);
            const progress = await this.#loadProgress(chapter.id);

            // Another chapter was opened while this one was loading.
            if (request !== this.#request) return;

            this.manga = manga;
            this.chapter = chapter;
            // A different total means the chapter changed, so start over.
            this.page = progress?.total === paths.length ? progress.page : 0;
            this.#paths = paths;
        } catch (e) {
            if (request === this.#request) this.error = String(e);
        } finally {
            if (request === this.#request) this.loading = false;
        }
    }

    /**
     * Downloads a chapter in the background, so it opens at once later.
     * Safe to call repeatedly: Rust won't download the same chapter twice.
     */
    async preload(manga: MangaSummary, chapter: ChapterSummary) {
        if (chapter.id === this.#preloaded) return;
        this.#preloaded = chapter.id;

        try {
            await downloadChapter(manga, chapter);
        } catch (e) {
            // Not worth bothering anyone. Opening it will try again.
            console.error("Couldn't preload chapter:", e);
            this.#preloaded = null;
        }
    }

    async close() {
        this.#request++;
        this.loading = false;
        this.error = null;
        this.#clear();
        await this.flush();
    }

    next() {
        this.goTo(this.page + 1);
    }

    previous() {
        this.goTo(this.page - 1);
    }

    /** Does nothing if there's no such page. */
    goTo(page: number) {
        if (page < 0 || page >= this.total || page === this.page) return;

        this.page = page;
        this.#saveSoon();
    }

    /** Saves your place right away if a save is waiting. */
    async flush() {
        const pending = this.#pendingSave;
        if (!pending) return;

        clearTimeout(pending.timer);
        await pending.run();
    }

    #clear() {
        this.manga = null;
        this.chapter = null;
        this.#paths = [];
        this.page = 0;
    }

    // Saves once you stop turning pages. Each new turn restarts the wait.
    #saveSoon() {
        if (this.chapter === null) return;

        // Copied now, because another chapter may be open by the time it runs.
        const chapterId = this.chapter.id;
        const progress: ReadProgress = {page: this.page, total: this.total};

        const run = async () => {
            this.#pendingSave = null;
            try {
                await saveProgress(chapterId, progress);
            } catch (e) {
                console.error("Couldn't save progress:", e);
            }
        };

        if (this.#pendingSave) clearTimeout(this.#pendingSave.timer);
        this.#pendingSave = {timer: setTimeout(run, SAVE_DELAY_MS), run};
    }

    // Losing your place shouldn't stop you from reading.
    async #loadProgress(chapterId: string): Promise<ReadProgress | null> {
        try {
            return await loadProgress(chapterId);
        } catch (e) {
            console.error("Couldn't load progress:", e);
            return null;
        }
    }
}