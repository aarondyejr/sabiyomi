export type ErrorKind = "offline" | "rateLimited" | "unavailable" | "notFound" | "storage" | "unknown";

/** What a failed Tauri command throws. */
export type AppError = {
    kind: ErrorKind;
    /** Technical, for bug reports. */
    message: string;
};

export type ErrorText = {
    icon: string;
    title: string;
    text: string;
};

const TEXTS: Record<ErrorKind, ErrorText> = {
    offline: {
        icon: "lucide:wifi-off",
        title: "Can't reach MangaDex",
        text: "Check your internet connection. Chapters you've downloaded still open from your library.",
    },
    rateLimited: {
        icon: "lucide:hourglass",
        title: "Too many requests",
        text: "MangaDex limits how much can be loaded at once. Wait a minute, then try again.",
    },
    unavailable: {
        icon: "lucide:server-off",
        title: "MangaDex isn't responding",
        text: "The problem is on their side, not yours. Try again in a few minutes.",
    },
    notFound: {
        icon: "lucide:search-x",
        title: "This isn't on MangaDex",
        text: "It may have been moved or taken down.",
    },
    storage: {
        icon: "lucide:hard-drive",
        title: "Can't use your library folder",
        text: "Sabiyomi couldn't read or save a file. Check that your disk isn't full, then try again.",
    },
    unknown: {
        icon: "lucide:circle-alert",
        title: "Something went wrong",
        text: "Try again. If it keeps happening, report it with the technical details below.",
    },
};

/** Anything can be thrown, so this makes sure it has a kind. */
export function toAppError(error: unknown): AppError {
    if (typeof error === "object" && error !== null && "kind" in error && "message" in error) {
        const {kind, message} = error as AppError;
        if (kind in TEXTS) return {kind, message};
    }
    return {kind: "unknown", message: error instanceof Error ? error.message : String(error)};
}

export function describeError(error: AppError): ErrorText {
    return TEXTS[error.kind];
}
