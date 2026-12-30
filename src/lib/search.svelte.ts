import {type MangaSummary, searchManga} from "./api";
import {type AppError, toAppError} from "./errors";

const TYPING_PAUSE_MS = 300;
const MIN_LENGTH = 2;
const LIMIT = 5;

export class Suggestions {
    results = $state<MangaSummary[]>([]);
    loading = $state(false);
    error = $state.raw<AppError | null>(null);

    #query = $state("");
    #answered = $state<string | null>(null);

    #timer: ReturnType<typeof setTimeout> | undefined;
    #wanted = "";
    // Goes up whenever earlier searches stop mattering.
    #request = 0;

    get query(): string {
        return this.#query;
    }

    /** Changing this is what starts a search. */
    set query(value: string) {
        this.#query = value;

        const title = value.trim();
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

    /** Searches for the same text again, after an error. */
    retry() {
        this.query = this.#query;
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
            const {manga} = await searchManga(title, {limit: LIMIT});
            if (request !== this.#request) return;

            this.results = manga;
            this.#answered = title;
        } catch (e) {
            if (request !== this.#request) return;

            this.results = [];
            this.#answered = null;
            this.error = toAppError(e);
            // So typing the same thing tries again.
            this.#wanted = "";
        }

        this.loading = false;
    }
}
