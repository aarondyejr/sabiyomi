export type DescriptionPart = {
    text: string;
    href?: string;
};

const LINK = /\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)/g;

/**
 * MangaDex descriptions are Markdown. Splits one into paragraphs of plain text
 * and links, and drops the rest of the formatting.
 */
export function parseDescription(description: string): DescriptionPart[][] {
    return description
        .replace(/\r/g, "")
        .split(/\s*-{3,}\s*|\n{2,}/)
        .map((paragraph) => parseLinks(paragraph.trim()))
        .filter((parts) => parts.length > 0);
}

/** Only the first part, as plain text. What follows is usually links and notes. */
export function summarize(description: string): string {
    const [first = []] = parseDescription(description);
    return first.map((part) => part.text).join("");
}

function parseLinks(paragraph: string): DescriptionPart[] {
    const parts: DescriptionPart[] = [];
    let end = 0;

    for (const match of paragraph.matchAll(LINK)) {
        parts.push({text: plain(paragraph.slice(end, match.index))}, {text: plain(match[1]), href: match[2]});
        end = match.index + match[0].length;
    }
    parts.push({text: plain(paragraph.slice(end))});

    return parts.filter((part) => part.text !== "");
}

function plain(text: string): string {
    return text.replace(/\*{1,3}|_{2,3}|^#+ /gm, "");
}
