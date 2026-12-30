import type {ChapterSummary} from "./api";

export type NextChapter = {
    /** The number of the next chapter, like "12.5". */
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
): NextChapter | null {
    const currentNumber = toNumber(current);
    if (currentNumber === null) return null;

    let nextNumber = Infinity;
    for (const chapter of chapters) {
        const number = toNumber(chapter);
        if (chapter.language !== current.language || number === null) continue;
        if (number > currentNumber && number < nextNumber) nextNumber = number;
    }
    if (nextNumber === Infinity) return null;

    const versions = chapters.filter(
        (chapter) => chapter.language === current.language && toNumber(chapter) === nextNumber,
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