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
// Opening chapters faster than this counts as skipping through them.
const SKIPPING_MS = 500;
const SKIP_PAUSE_MS = 400;

// A chapter on its way. Its pages can be read while the rest still downloads.
class Download {
    paths = $state<string[]>([]);
    /** How many pages there will be. 0 until the first one is ready. */
    total = $state(0);
    error = $state<string | null>(null);
    /** Settles once there's something to read, or nothing ever will be. */
    started: Promise<void>;

    constructor(manga: MangaSummary, chapter: ChapterSummary) {
        let finished = false;

        this.started = new Promise((resolve, reject) => {
            downloadChapter(manga, chapter, ({path, total}) => {
                // The full list already has this one.
                if (finished) return;

                this.paths.push(path);
                this.total = total;
                resolve();
            })
                .then((paths) => {
                    finished = true;
                    if (paths.length === 0) throw "This chapter has no pages.";

                    this.paths = paths;
                    this.total = paths.length;
                    resolve();
                })
                .catch((e) => {
                    this.error = String(e);
                    reject(e);
                })
                .finally(() => inProgress.delete(chapter.id));
        });
    }
}

// Shared by every reader, so opening a chapter that's already being preloaded
// picks up the pages it has so far.
const inProgress = new Map<string, Download>();

function startDownload(manga: MangaSummary, chapter: ChapterSummary): Download {
    let download = inProgress.get(chapter.id);
    if (!download) {
        download = new Download(manga, chapter);
        inProgress.set(chapter.id, download);
    }
    return download;
}

export class Reader {
    /** What's open, or null. */
    manga = $state<MangaSummary | null>(null);
    chapter = $state<ChapterSummary | null>(null);
    /** The current page, counting from 0. */
    page = $state(0);

    // From opening a chapter until its first page is ready.
    #opening = $state(false);
    #openError = $state<string | null>(null);
    #download = $state<Download | null>(null);

    // The save that's waiting to happen, if any.
    #pendingSave: { timer: ReturnType<typeof setTimeout>; run: () => Promise<void> } | null = null;
    #preloaded: string | null = null;
    // Goes up with every open or close, so a slow download can tell it's outdated.
    #request = 0;
    #lastOpened = 0;

    // Getters instead of $derived fields, so their order in the file doesn't
    // matter. They still update on screen, because they read $state.

    /** How many pages the chapter has, including any still on their way. */
    get total(): number {
        return this.#download?.total ?? 0;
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

    /** The address of the current page for an <img>, or null if it isn't ready yet. */
    get src(): string | null {
        const path = this.#download?.paths[this.page];
        return path ? convertFileSrc(path) : null;
    }

    /** True while the current page is on its way, not just the whole chapter. */
    get loading(): boolean {
        return this.#opening || (this.isOpen && !this.src && !this.error);
    }

    /** Only set if it stops you from seeing the current page. */
    get error(): string | null {
        if (this.#openError) return this.#openError;
        return this.src ? null : (this.#download?.error ?? null);
    }

    /** How far the download is, or null before the first page. */
    get downloaded(): { done: number; total: number } | null {
        return this.isOpen ? {done: this.#download!.paths.length, total: this.total} : null;
    }

    /**
     * Opens a chapter where you left off, as soon as it has a page to show.
     * The rest keeps downloading. Failures end up in `error`.
     */
    async open(manga: MangaSummary, chapter: ChapterSummary) {
        const request = ++this.#request;

        const skipping = Date.now() - this.#lastOpened < SKIPPING_MS;
        this.#lastOpened = Date.now();

        this.#opening = true;
        this.#openError = null;
        this.#clear();

        try {
            // Finish saving first, in case it's this same chapter being reopened.
            await this.flush();

            // Someone skipping through chapters only wants the one they stop at.
            if (skipping) {
                await new Promise((resolve) => setTimeout(resolve, SKIP_PAUSE_MS));
                if (request !== this.#request) return;
            }

            const download = startDownload(manga, chapter);
            await download.started;
            const progress = await this.#loadProgress(chapter.id);

            // Another chapter was opened while this one was loading.
            if (request !== this.#request) return;

            this.manga = manga;
            this.chapter = chapter;
            // A different total means the chapter changed, so start over.
            this.page = progress?.total === download.total ? progress.page : 0;
            this.#download = download;

            // There's no page to turn here, which is what normally saves your place.
            if (this.total === 1 && !progress) this.#saveSoon();
        } catch (e) {
            if (request === this.#request) this.#openError = String(e);
        } finally {
            if (request === this.#request) this.#opening = false;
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
            await startDownload(manga, chapter).started;
        } catch (e) {
            // Not worth bothering anyone. Opening it will try again.
            console.error("Couldn't preload chapter:", e);
            this.#preloaded = null;
        }
    }

    async close() {
        this.#request++;
        this.#opening = false;
        this.#openError = null;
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
        this.#download = null;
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