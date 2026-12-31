import {Channel, convertFileSrc, invoke} from "@tauri-apps/api/core";

export type MangaSummary = {
    id: string;
    title: string;
    description: string | null;
    status: string;
    authors: string[];
    cover: string | null;
};

export type ChapterSummary = {
    id: string;
    volume: string | null;
    chapterNumber: string | null;
    title: string | null;
    pageCount: number;
    language: string;
    groups: string[];
    readable: boolean;
    externalUrl: string | null;
};

export type SearchResults = {
    manga: MangaSummary[];
    /** How many there are in all, not just in these. */
    total: number;
};

export type ChapterBatch = {
    chapters: ChapterSummary[];
    /** How many there are in all, not just in this batch. */
    total: number;
};

export type CoverSize = "small" | "medium";

export type DownloadedPage = {
    path: string;
    total: number;
};

/** `page` counts from 0. */
export type ReadProgress = {
    page: number;
    total: number;
};

export type LastRead = {
    mangaId: string;
    chapterNumber: string | null,
    chapterId: string;
    page: number;
    total: number;
};

// Every function here throws a string if Rust returns an error.

export function searchManga(
    title: string,
    options: { preferredLang?: string; limit?: number; offset?: number } = {},
): Promise<SearchResults> {
    return invoke("search_manga", {title, ...options});
}

export function fetchChapters(mangaId: string, lang = "en"): Promise<ChapterSummary[]> {
    return invoke("fetch_chapters", {mangaId, lang});
}

/** One part of the list, in reading order. MangaDex gives at most 500 at once. */
export function fetchChapterBatch(
    mangaId: string,
    limit: number,
    offset: number,
    lang = "en",
): Promise<ChapterBatch> {
    return invoke("fetch_chapter_batch", {mangaId, lang, limit, offset});
}

/** Every manga with at least one downloaded chapter, by title. */
export function listLibrary(): Promise<MangaSummary[]> {
    return invoke("list_library");
}

/** The downloaded chapters of one manga, in reading order. */
export function listLibraryChapters(mangaId: string): Promise<ChapterSummary[]> {
    return invoke("list_library_chapters", {mangaId});
}

/** One manga by its ID. Works offline if it's in the library. */
export function getManga(mangaId: string, lang?: string): Promise<MangaSummary> {
    return invoke("get_manga", {mangaId, lang});
}

/**
 * Downloads a chapter if needed, and gives back its pages in reading order.
 * `onPage` runs as each one is ready, but not for a chapter that's already
 * downloaded.
 */
export function downloadChapter(
    manga: MangaSummary,
    chapter: ChapterSummary,
    onPage: (page: DownloadedPage) => void = () => {
    },
): Promise<string[]> {
    return invoke("download_chapter", {manga, chapter, onPage: new Channel(onPage)});
}

/** Downloads the cover the first time. Null if the manga has none. */
export async function getCover(
    manga: MangaSummary,
    size: CoverSize = "medium",
): Promise<string | null> {
    const path = await invoke<string | null>("download_cover", {manga, size});
    return path && convertFileSrc(path);
}

/** Gives back null if the chapter has never been read. */
export function loadProgress(chapterId: string): Promise<ReadProgress | null> {
    return invoke("load_progress", {chapterId});
}

export function saveProgress(chapterId: string, mangaId: string, chapterNumber: string | null, progress: ReadProgress): Promise<void> {
    const save = invoke<void>("save_progress", {chapterId, mangaId, chapterNumber, progress});
    lastSave = save.catch(() => {
    });
    return save;
}

/** One per manga in the library, leaving out any you haven't started. */
export async function listLastRead(): Promise<LastRead[]> {
    await savesToFinish();
    return invoke("list_last_read");
}

/** Progress for several chapters at once, by chapter ID. Leaves out unread ones. */
export async function listProgress(chapterIds: string[]): Promise<Record<string, ReadProgress>> {
    await savesToFinish();
    return invoke("list_progress", {chapterIds});
}

/** The newest version on GitHub, or null if this is already it. */
export function newerVersion(): Promise<string | null> {
    return invoke("newer_version");
}

// The reader saves on its way out, while the next page is already loading.
async function savesToFinish() {
    await new Promise((resolve) => setTimeout(resolve));
    await lastSave;
}

let lastSave: Promise<void> = Promise.resolve();
