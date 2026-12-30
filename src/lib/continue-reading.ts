// Works out what to read next in a manga, for the band on its cover and the
// button on its page.
import {
    type ChapterSummary,
    fetchChapters,
    type LastRead,
    listLibraryChapters,
    type ReadProgress,
} from "./api";
import {findNextChapter, type NearbyChapter} from "./next-chapter";

export type ContinueReading = {
    /** Like "12.5", or null for a one-shot. */
    chapterNumber: string | null;
    /** The page you're on, counting from 0. Null if you haven't started it. */
    page: number | null;
    /** Null if you haven't started it. */
    total: number | null;
    /** True if your group didn't do this chapter, so you get to pick another. */
    pickGroup: boolean;
    /** Opens the reader in the right place. */
    href: string;
};

/** Getting to the last page counts as reading it. */
export function isFinished(progress: ReadProgress): boolean {
    return progress.page >= progress.total - 1;
}

/**
 * The chapter you're in the middle of, or the one after it if you finished.
 * Null if there's nothing left to read.
 *
 * Pass `chapters` if you already have all of them. Otherwise this looks through
 * the downloaded ones, and asks MangaDex if that's not enough.
 */
export async function findContinueReading(
    lastRead: LastRead,
    chapters?: ChapterSummary[],
): Promise<ContinueReading | null> {
    const {mangaId, chapterId, page, total} = lastRead;

    const known = chapters ?? (await listLibraryChapters(mangaId));
    const current = known.find((chapter) => chapter.id === chapterId);
    if (!current) return null;

    if (!isFinished(lastRead)) {
        const {chapterNumber} = current;
        return {chapterNumber, page, total, pickGroup: false, href: readerLink(mangaId, chapterId)};
    }

    const next = chapters
        ? findNextChapter(chapters, current)
        : await findNext(mangaId, current, known);
    if (!next) return null;

    return {
        chapterNumber: next.chapterNumber,
        page: null,
        total: null,
        pickGroup: !next.sameGroup,
        // Picking a group happens on the end screen of the chapter before it.
        href: next.sameGroup
            ? readerLink(mangaId, next.sameGroup.id)
            : `${readerLink(mangaId, chapterId)}&finished`,
    };
}

function readerLink(mangaId: string, chapterId: string): string {
    return `/manga/${mangaId}?chapter=${chapterId}`;
}

async function findNext(
    mangaId: string,
    current: ChapterSummary,
    downloaded: ChapterSummary[],
): Promise<NearbyChapter | null> {
    const next = findNextChapter(downloaded, current);

    // The reader downloads the next chapter ahead of time, so it's usually here.
    // A bigger jump could mean there's a chapter in between that isn't.
    if (next?.sameGroup) {
        const jump = Number(next.chapterNumber) - Number(current.chapterNumber);
        if (jump <= 1) return next;
    }

    try {
        return findNextChapter(await fetchChaptersInTurn(mangaId, current.language), current);
    } catch {
        // Offline, so a downloaded chapter is the only kind that can be read.
        return next;
    }
}

// Asks MangaDex about one manga at a time, and only once until the app is
// restarted. A big library would go over its limits otherwise.
const fetched = new Map<string, Promise<ChapterSummary[]>>();
let queue: Promise<unknown> = Promise.resolve();

function fetchChaptersInTurn(mangaId: string, language: string): Promise<ChapterSummary[]> {
    const key = `${mangaId}/${language}`;
    const earlier = fetched.get(key);
    if (earlier) return earlier;

    const request = queue.then(() => fetchChapters(mangaId, language));
    fetched.set(key, request);
    // If it failed, the next one still gets its turn, and this can be retried.
    queue = request.catch(() => fetched.delete(key));
    return request;
}
