// Several groups often translate the same chapter. This puts those versions
// together, so a chapter only shows up once in a list.
import type {ChapterSummary, ReadProgress} from "./api";
import {isFinished} from "./continue-reading";

export type ChapterVersions = {
    /** The version to show and open. */
    main: ChapterSummary;
    /** The same chapter by other groups. */
    others: ChapterSummary[];
};

/**
 * Keeps the order the chapters are in. For each one, the main version is the
 * one you've read, or else one by `favoriteGroups`, or else by whichever group
 * did the most chapters.
 */
export function groupChapters(
    chapters: ChapterSummary[],
    progress: Record<string, ReadProgress>,
    favoriteGroups: string[],
): ChapterVersions[] {
    const sameChapter: ChapterSummary[][] = [];
    const byNumber = new Map<number, ChapterSummary[][]>();

    for (const chapter of chapters) {
        const number = parseFloat(chapter.chapterNumber ?? "");
        // Without a number, there's no telling what it's a version of.
        const candidates = Number.isNaN(number) ? [] : (byNumber.get(number) ?? []);

        const match = candidates.find((versions) => versions.every((one) => couldBeSame(one, chapter)));
        if (match) {
            match.push(chapter);
            continue;
        }

        const versions = [chapter];
        sameChapter.push(versions);
        if (!Number.isNaN(number)) byNumber.set(number, [...candidates, versions]);
    }

    const chapterCounts = new Map<string, number>();
    for (const group of chapters.flatMap((chapter) => chapter.groups)) {
        chapterCounts.set(group, (chapterCounts.get(group) ?? 0) + 1);
    }

    // Compared from left to right, so each one only matters if the ones before
    // it are a tie.
    const score = (chapter: ChapterSummary) => {
        const read = progress[chapter.id];
        return [
            read ? (isFinished(read) ? 1 : 2) : 0,
            chapter.readable ? 1 : 0,
            chapter.groups.some((group) => favoriteGroups.includes(group)) ? 1 : 0,
            Math.max(0, ...chapter.groups.map((group) => chapterCounts.get(group) ?? 0)),
        ];
    };

    return sameChapter.map((versions) => {
        // Sorting keeps ties in the order they were in.
        const [main, ...others] = versions
            .map((chapter) => ({chapter, score: score(chapter)}))
            .sort((a, b) => compare(b.score, a.score))
            .map(({chapter}) => chapter);

        return {main, others};
    });
}

// Some manga start again from chapter 1 in every volume. Groups don't always
// fill in the volume though, so a missing one matches any.
function couldBeSame(a: ChapterSummary, b: ChapterSummary): boolean {
    return !a.volume || !b.volume || a.volume === b.volume;
}

function compare(a: number[], b: number[]): number {
    for (let i = 0; i < a.length; i++) {
        if (a[i] !== b[i]) return a[i] - b[i];
    }
    return 0;
}
