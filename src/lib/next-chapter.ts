import type {ChapterSummary} from "./api";

export type NearbyChapter = {
    /** The number of that chapter, like "12.5". */
    chapterNumber: string;
    /** The version to open: same group, and readable in the app. */
    sameGroup: ChapterSummary | null;
    /**
     * Every other version of it, readable ones first. Offer these when
     * `sameGroup` is null. Check `readable`, since some may be on other sites.
     */
    others: ChapterSummary[];
};

/**
 * Finds what comes after a chapter, or null if it's the last one.
 *
 * The next number always wins over the group, so if the group skipped a
 * chapter, you get the other versions of it instead of a silent jump.
 */
export function findNextChapter(
    chapters: ChapterSummary[],
    current: ChapterSummary,
): NearbyChapter | null {
    return findNearby(chapters, current, 1);
}

/** The same, but for what comes before. Null if it's the first one. */
export function findPreviousChapter(
    chapters: ChapterSummary[],
    current: ChapterSummary,
): NearbyChapter | null {
    return findNearby(chapters, current, -1);
}

// `direction` is 1 for after and -1 for before.
function findNearby(
    chapters: ChapterSummary[],
    current: ChapterSummary,
    direction: 1 | -1,
): NearbyChapter | null {
    const currentNumber = toNumber(current);
    if (currentNumber === null) return null;

    // The closest number on the right side of the current one.
    let nearest: number | null = null;
    let shortest = Infinity;
    for (const chapter of chapters) {
        const number = toNumber(chapter);
        if (chapter.language !== current.language || number === null) continue;

        const distance = (number - currentNumber) * direction;
        if (distance > 0 && distance < shortest) {
            shortest = distance;
            nearest = number;
        }
    }
    if (nearest === null) return null;

    const versions = chapters.filter(
        (chapter) => chapter.language === current.language && toNumber(chapter) === nearest,
    );
    const readable = versions.filter((chapter) => chapter.readable);

    // Exactly the same groups is a better match than sharing one of them.
    const sameGroup =
        readable.find((chapter) => hasSameGroups(chapter, current)) ??
        readable.find((chapter) => sharesAGroup(chapter, current)) ??
        null;

    return {
        chapterNumber: versions[0].chapterNumber!,
        sameGroup,
        others: [...readable, ...versions.filter((chapter) => !chapter.readable)].filter(
            (chapter) => chapter !== sameGroup,
        ),
    };
}

function toNumber(chapter: ChapterSummary): number | null {
    const number = parseFloat(chapter.chapterNumber ?? "");
    return Number.isNaN(number) ? null : number;
}

// Two chapters with no group at all count as the same.
function hasSameGroups(a: ChapterSummary, b: ChapterSummary): boolean {
    return a.groups.length === b.groups.length && a.groups.every((group) => b.groups.includes(group));
}

function sharesAGroup(a: ChapterSummary, b: ChapterSummary): boolean {
    return a.groups.some((group) => b.groups.includes(group));
}