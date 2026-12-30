// Search suggestions while someone types: waits for a pause before asking
// MangaDex, and ignores answers that arrive too late.
//
//     const suggestions = new Suggestions();
//
//     <Input bind:value={suggestions.query} />
//     {#each suggestions.results as manga (manga.id)} ... {/each}
import {type MangaSummary, searchManga} from "./api";

const TYPING_PAUSE_MS = 300;
const MIN_LENGTH = 2;
const LIMIT = 5;

export class Suggestions {
    /** Up to 5 manga. The old ones stay until new ones arrive, to avoid flicker. */
    results = $state<MangaSummary[]>([]);
    /** True from when a search is due until its answer arrives. */
    loading = $state(false);
    error = $state<string | null>(null);

    #query = $state("");
    // What `results` are for, or null if nothing has been found out yet.
    #answered = $state<string | null>(null);

    #timer: ReturnType<typeof setTimeout> | undefined;
    // What's being waited for or asked, without the spaces around it.
    #wanted = "";
    // Goes up whenever earlier searches stop mattering, so a slow one can tell.
    #request = 0;

    get query(): string {
        return this.#query;
    }

    /** Changing this is what starts a search. */
    set query(value: string) {
        this.#query = value;

        const title = value.trim();
        // Only a space was added, or the same text was set again.
        if (title === this.#wanted) return;

        this.cancel();
        this.error = null;

        if (title.length < MIN_LENGTH) {
            this.results = [];
            this.#answered = null;
            return;
        }

        this.#wanted = title;
        this.loading = true;

        const request = this.#request;
        this.#timer = setTimeout(() => this.#search(title, request), TYPING_PAUSE_MS);
    }

    /** True when MangaDex answered, but had nothing. */
    get noMatches(): boolean {
        return !this.loading && this.#answered !== null && this.results.length === 0;
    }

    /** Stops any search in progress but keeps the text. Call it on Enter. */
    cancel() {
        clearTimeout(this.#timer);
        this.#request++;
        this.#wanted = "";
        this.loading = false;
    }

    /** Empties everything, including the text. */
    clear() {
        this.cancel();
        this.#query = "";
        this.results = [];
        this.#answered = null;
        this.error = null;
    }

    async #search(title: string, request: number) {
        try {
            const results = await searchManga(title, {limit: LIMIT});
            if (request !== this.#request) return;

            this.results = results;
            this.#answered = title;
        } catch (e) {
            if (request !== this.#request) return;

            this.results = [];
            this.#answered = null;
            this.error = String(e);
            // So that typing the same thing again gives it another try.
            this.#wanted = "";
        }

        this.loading = false;
    }
}
