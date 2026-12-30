import {
    type ChapterSummary,
    fetchChapters,
    type LastRead,
    listLibraryChapters,
    type ReadProgress,
} from "./api";
import {findNextChapter, type NearbyChapter} from "./next-chapter";

export type ContinueReading = {
    /** The chapter that `href` opens. */
    chapterId: string;
    chapterNumber: string | null;
    /** Null if you haven't started it. */
    page: number | null;
    total: number | null;
    pickGroup: boolean;
    href: string;
};

/** Getting to the last page counts as reading it. */
export function isFinished(progress: ReadProgress): boolean {
    return progress.page >= progress.total - 1;
}

/**
 * The chapter you're in the middle of, or the next one if you finished it. Null
 * if there's nothing left. Pass `chapters` if you already have the full list.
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
        return {
            chapterId,
            chapterNumber,
            page,
            total,
            pickGroup: false,
            href: readerLink(mangaId, chapterId),
        };
    }

    const next = chapters
        ? findNextChapter(chapters, current)
        : await findNext(mangaId, current, known);
    if (!next) return null;

    return {
        chapterId: next.sameGroup?.id ?? chapterId,
        chapterNumber: next.chapterNumber,
        page: null,
        total: null,
        pickGroup: !next.sameGroup,
        // Groups are picked on the end screen of the chapter before.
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

    // A bigger jump could mean a chapter in between isn't downloaded.
    if (next?.sameGroup) {
        const jump = Number(next.chapterNumber) - Number(current.chapterNumber);
        if (jump <= 1) return next;
    }

    try {
        return findNextChapter(await fetchChaptersInTurn(mangaId, current.language), current);
    } catch {
        // Offline, so only downloaded chapters can be read.
        return next;
    }
}

// One manga at a time, once per launch, to stay under MangaDex's limits.
const fetched = new Map<string, Promise<ChapterSummary[]>>();
let queue: Promise<unknown> = Promise.resolve();

function fetchChaptersInTurn(mangaId: string, language: string): Promise<ChapterSummary[]> {
    const key = `${mangaId}/${language}`;
    const earlier = fetched.get(key);
    if (earlier) return earlier;

    const request = queue.then(() => fetchChapters(mangaId, language));
    fetched.set(key, request);
    queue = request.catch(() => fetched.delete(key));
    return request;
}
