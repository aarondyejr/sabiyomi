// One typed function per Tauri command. If you rename a command, an argument
// or a field in Rust, this is the only file on the frontend to update.
import {Channel, convertFileSrc, invoke} from "@tauri-apps/api/core";

export type MangaSummary = {
    id: string;
    title: string;
    description: string | null;
    status: string;
    authors: string[];
    /** The cover's filename on MangaDex, or null if there isn't one. */
    cover: string | null;
};

export type ChapterSummary = {
    id: string;
    volume: string | null;
    chapterNumber: string | null;
    title: string | null;
    pageCount: number;
    language: string;
    /** Who translated it. Empty if there's no group. */
    groups: string[];
    /** False when the chapter can't be opened in the app. */
    readable: boolean;
    /** Where to read it instead, if it's hosted on another site. */
    externalUrl: string | null;
};

/** A page that just finished downloading. */
export type DownloadedPage = {
    path: string;
    /** How many pages the chapter has in all. */
    total: number;
};

/** `page` counts from 0. */
export type ReadProgress = {
    page: number;
    total: number;
};

/** The chapter you read most recently in a manga, and how far you got. */
export type LastRead = {
    mangaId: string;
    chapterId: string;
    /** Counts from 0. */
    page: number;
    total: number;
};

// Every function here throws a string if Rust returns an error.

// Online: these ask MangaDex.

export function searchManga(
    title: string,
    options: { preferredLang?: string; limit?: number } = {},
): Promise<MangaSummary[]> {
    return invoke("search_manga", {title, ...options});
}

export function fetchChapters(mangaId: string, lang = "en"): Promise<ChapterSummary[]> {
    return invoke("fetch_chapters", {mangaId, lang});
}

// Offline: these read what's saved on this computer.

/** Every manga with at least one downloaded chapter, by title. */
export function listLibrary(): Promise<MangaSummary[]> {
    return invoke("list_library");
}

/** The downloaded chapters of one manga, in reading order. */
export function listLibraryChapters(mangaId: string): Promise<ChapterSummary[]> {
    return invoke("list_library_chapters", {mangaId});
}

// Either: looks on this computer first, then asks MangaDex.

/** One manga by its ID. Works offline if it's in the library. */
export function getManga(mangaId: string, lang?: string): Promise<MangaSummary> {
    return invoke("get_manga", {mangaId, lang});
}

// Reading: works offline for chapters that are already downloaded.

/**
 * Downloads a chapter if needed. Gives back file paths, in reading order.
 * The manga and chapter details are saved with it, for reading offline.
 *
 * `onPage` runs for every page as soon as it's ready, in reading order. It never
 * runs for a chapter that's already downloaded, or one that's being downloaded
 * by an earlier call.
 */
export function downloadChapter(
    manga: MangaSummary,
    chapter: ChapterSummary,
    onPage: (page: DownloadedPage) => void = () => {},
): Promise<string[]> {
    return invoke("download_chapter", {manga, chapter, onPage: new Channel(onPage)});
}

/**
 * The address of a manga's cover, ready for an <img>, or null if it has none.
 * Downloads it the first time, so it works offline afterwards.
 */
export async function getCover(manga: MangaSummary): Promise<string | null> {
    const path = await invoke<string | null>("download_cover", {manga});
    return path && convertFileSrc(path);
}

/** Gives back null if the chapter has never been read. */
export function loadProgress(chapterId: string): Promise<ReadProgress | null> {
    return invoke("load_progress", {chapterId});
}

export function saveProgress(chapterId: string, progress: ReadProgress): Promise<void> {
    const save = invoke<void>("save_progress", {chapterId, progress});
    // Only for waiting on. Whoever called this still gets the error.
    lastSave = save.catch(() => {});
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

// Leaving the reader saves your place while the next page is already loading,
// so this gives that a chance to start, then to finish.
async function savesToFinish() {
    await new Promise((resolve) => setTimeout(resolve));
    await lastSave;
}

let lastSave: Promise<void> = Promise.resolve();
