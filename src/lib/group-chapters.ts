import type {ChapterSummary, ReadProgress} from "./api";
import {isFinished} from "./continue-reading";

export type ChapterVersions = {
    main: ChapterSummary;
    others: ChapterSummary[];
};

/**
 * Puts versions of the same chapter together. The main one is what you've read,
 * or else by `favoriteGroups`, or else by the group with the most chapters.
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

    // Earlier entries win over later ones.
    const score = (chapter: ChapterSummary) => {
        const read = progress[chapter.id];
        return [
            read ? (isFinished(read) ? 1 : 2) : 0,
            chapter.readable ? 2 : chapter.externalUrl ? 1 : 0,
            chapter.groups.some((group) => favoriteGroups.includes(group)) ? 1 : 0,
            Math.max(0, ...chapter.groups.map((group) => chapterCounts.get(group) ?? 0)),
        ];
    };

    return sameChapter.map((versions) => {
        const [main, ...others] = versions
            .map((chapter) => ({chapter, score: score(chapter)}))
            .sort((a, b) => compare(b.score, a.score))
            .map(({chapter}) => chapter);

        return {main, others};
    });
}

// Some manga restart their numbering every volume, but not every group says which.
function couldBeSame(a: ChapterSummary, b: ChapterSummary): boolean {
    return !a.volume || !b.volume || a.volume === b.volume;
}

function compare(a: number[], b: number[]): number {
    for (let i = 0; i < a.length; i++) {
        if (a[i] !== b[i]) return a[i] - b[i];
    }
    return 0;
}
