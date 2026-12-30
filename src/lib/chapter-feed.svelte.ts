import {type ChapterSummary, fetchChapterBatch, listLibraryChapters} from "./api";

const FIRST_BATCH = 100;
const BATCH = 500;
const FRESH_MS = 5 * 60 * 1000;

const recent = new Map<string, { chapters: ChapterSummary[]; loadedAt: number }>();

// TODO: review changes (fix 1: shows the first 100, then adds the rest)
export class ChapterFeed {
    /** In reading order. Grows while `loading`. */
    chapters = $state.raw<ChapterSummary[]>([]);
    loading = $state(true);
    /** True if MangaDex couldn't be reached, so these are the downloaded ones. */
    offline = $state(false);
    error = $state<string | null>(null);

    // Goes up with every load, so outdated ones can tell.
    #request = 0;

    /** Shows the first chapters as soon as they're here, then adds the rest. */
    async load(mangaId: string) {
        const request = ++this.#request;
        const outdated = () => request !== this.#request;

        const earlier = recent.get(mangaId);
        const fresh = earlier && Date.now() - earlier.loadedAt < FRESH_MS;

        this.chapters = fresh ? earlier.chapters : [];
        this.loading = !fresh;
        this.offline = false;
        this.error = null;
        if (fresh) return;

        try {
            const first = await fetchChapterBatch(mangaId, FIRST_BATCH, 0);
            if (outdated()) return;
            this.#add(first.chapters);

            const rest = [];
            for (let offset = FIRST_BATCH; offset < first.total; offset += BATCH) {
                const batch = fetchChapterBatch(mangaId, BATCH, offset);
                // It's awaited below, but might fail before its turn.
                batch.catch(() => {});
                rest.push(batch);
            }
            for (const batch of rest) {
                const {chapters} = await batch;
                if (outdated()) return;
                this.#add(chapters);
            }

            recent.set(mangaId, {chapters: this.chapters, loadedAt: Date.now()});
        } catch (e) {
            if (outdated()) return;

            if (this.chapters.length > 0) this.error = String(e);
            else await this.#loadDownloaded(mangaId, outdated);
        }

        if (!outdated()) this.loading = false;
    }

    async #loadDownloaded(mangaId: string, outdated: () => boolean) {
        try {
            const chapters = await listLibraryChapters(mangaId);
            if (outdated()) return;

            this.chapters = chapters;
            this.offline = true;
        } catch (e) {
            if (!outdated()) this.error = String(e);
        }
    }

    // A chapter uploaded in the meantime can push one into two batches.
    #add(chapters: ChapterSummary[]) {
        const known = new Set(this.chapters.map((chapter) => chapter.id));
        this.chapters = [...this.chapters, ...chapters.filter((chapter) => !known.has(chapter.id))];
    }
}
