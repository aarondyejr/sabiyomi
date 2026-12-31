const KEY = "readerTipsSeen";

/** True if someone already closed the reader's tips on this computer. */
export function tipsSeen(): boolean {
    try {
        return localStorage.getItem(KEY) !== null;
    } catch {
        return false;
    }
}

export function markTipsSeen() {
    try {
        localStorage.setItem(KEY, "yes");
    } catch (e) {
        // They'll show again next time, which is fine.
        console.error("Couldn't remember the reader tips:", e);
    }
}
