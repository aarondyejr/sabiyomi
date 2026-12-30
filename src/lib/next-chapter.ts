import type {ChapterSummary} from "./api";

export type NearbyChapter = {
    chapterNumber: string;
    sameGroup: ChapterSummary | null;
    others: ChapterSummary[];
};

/**
 * Finds what comes after a chapter, or null if it's the last one. If the group
 * skipped it, you get other groups' versions instead of a later chapter.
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

    // Exactly the same groups beats sharing one.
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

function hasSameGroups(a: ChapterSummary, b: ChapterSummary): boolean {
    return a.groups.length === b.groups.length && a.groups.every((group) => b.groups.includes(group));
}

function sharesAGroup(a: ChapterSummary, b: ChapterSummary): boolean {
    return a.groups.some((group) => b.groups.includes(group));
}