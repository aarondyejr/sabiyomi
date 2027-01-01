const MAX = 4;
const STEP = 0.25;

// Filling a big window with a webtoon would only show one panel at a time.
const STRIP_RATIO = 3;
const STRIP_WIDTH = 1000;

/**
 * How big the page is and where, in pixels. 100% is when the whole page fits,
 * or for the long pages of a webtoon, when it's a good width to read.
 */
export class Zoom {
    viewWidth = $state(0);
    viewHeight = $state(0);

    #pageWidth = $state(0);
    #pageHeight = $state(0);

    /** A number is how far you zoomed in, where 1 is 100%. */
    #mode = $state<"fitPage" | "fitWidth" | number>("fitPage");

    // How far the middle of the page is from the middle of the window.
    #x = $state(0);
    #y = $state(0);

    #animate = $state(false);

    // The whole page in the window. `#scale` is how many times bigger than this it is.
    readonly #fitted = $derived.by(() => {
        if (!this.#pageWidth) return {width: 0, height: 0};

        const ratio = Math.min(this.viewWidth / this.#pageWidth, this.viewHeight / this.#pageHeight);
        return {width: this.#pageWidth * ratio, height: this.#pageHeight * ratio};
    });

    readonly #isStrip = $derived(this.#pageHeight > this.#pageWidth * STRIP_RATIO);

    readonly #widthScale = $derived.by(() => {
        if (!this.#fitted.width) return 1;

        const width = this.#isStrip ? Math.min(this.viewWidth, STRIP_WIDTH) : this.viewWidth;
        return Math.max(1, width / this.#fitted.width);
    });

    /** The scale that counts as 100%. */
    readonly #full = $derived(this.#isStrip ? this.#widthScale : 1);

    readonly #scale = $derived.by(() => {
        if (this.#mode === "fitPage") return 1;
        if (this.#mode === "fitWidth") return this.#widthScale;
        return Math.max(1, this.#mode * this.#full);
    });

    readonly percent = $derived((this.#scale / this.#full) * 100);

    readonly width = $derived(Math.round(this.#fitted.width * this.#scale));
    readonly height = $derived(Math.round(this.#fitted.height * this.#scale));

    // The page always covers the spot it had before you zoomed in. Stopping at the
    // window's edges instead would pull it away from the mouse when there's space beside it.
    readonly #maxX = $derived(
        this.#mode === "fitWidth" ? this.#hiddenX : (this.width - this.#fitted.width) / 2
    );
    readonly #maxY = $derived((this.height - this.#fitted.height) / 2);

    readonly left = $derived(Math.round((this.viewWidth - this.width) / 2 + clamp(this.#x, this.#maxX)));
    readonly top = $derived(Math.round((this.viewHeight - this.height) / 2 + clamp(this.#y, this.#maxY)));

    readonly canPan = $derived(this.#scale > 1);
    readonly canZoomIn = $derived(this.percent < MAX * 100);
    readonly canZoomOut = $derived(this.#scale > 1);

    get fitsWidth(): boolean {
        return this.#mode === "fitWidth";
    }

    /** True while a change should be smooth, and false while it has to keep up with the mouse. */
    get animate(): boolean {
        return this.#animate;
    }

    /** Call when a page has loaded. Keeps the zoom, but starts where you start reading. */
    showPage(image: HTMLImageElement, direction: "ltr" | "rtl") {
        this.#pageWidth = image.naturalWidth;
        this.#pageHeight = image.naturalHeight;
        this.#animate = false;
        this.#goToStart(direction);
    }

    /** Keeps whatever is at this point of the window in place. */
    zoomBy(factor: number, atX: number, atY: number, animate: boolean) {
        this.#zoomTo((this.percent / 100) * factor, atX, atY, animate);
    }

    /** To the next or previous 25%. */
    step(direction: 1 | -1) {
        // The bit extra is so 124.9% doesn't count as below 125%.
        const steps = this.percent / 100 / STEP;
        const next = direction === 1 ? Math.floor(steps + 0.01) + 1 : Math.ceil(steps - 0.01) - 1;
        this.#zoomTo(next * STEP, this.viewWidth / 2, this.viewHeight / 2, true);
    }

    /** Back to the whole page. */
    reset() {
        this.#animate = true;
        this.#mode = "fitPage";
        this.#x = 0;
        this.#y = 0;
    }

    toggleFitWidth(direction: "ltr" | "rtl") {
        if (this.fitsWidth) return this.reset();

        this.#animate = true;
        this.#mode = "fitWidth";
        this.#goToStart(direction);
    }

    /** Stops at the ends of the page. */
    pan(x: number, y: number, animate = false) {
        this.#animate = animate;
        this.#x = clamp(this.#x + x, this.#maxX);
        this.#y = clamp(this.#y + y, this.#maxY);
    }

    #zoomTo(level: number, atX: number, atY: number, animate: boolean) {
        const before = this.#scale;
        // From here, so resizing the window while zoomed can't make it jump.
        const oldX = clamp(this.#x, this.#maxX);
        const oldY = clamp(this.#y, this.#maxY);

        const limited = Math.min(level, MAX);
        this.#animate = animate;
        this.#mode = limited * this.#full <= 1 ? "fitPage" : limited;

        // Everything moves away from that point as much as the page grows.
        const growth = this.#scale / before;
        const pointX = atX - this.viewWidth / 2;
        const pointY = atY - this.viewHeight / 2;
        this.#x = clamp(pointX - (pointX - oldX) * growth, this.#maxX);
        this.#y = clamp(pointY - (pointY - oldY) * growth, this.#maxY);
    }

    #goToStart(direction: "ltr" | "rtl") {
        this.#x = direction === "rtl" ? -this.#hiddenX : this.#hiddenX;
        this.#y = this.#maxY;
    }

    /** How much of the page doesn't fit on each side when it's in the middle. */
    get #hiddenX(): number {
        return Math.max(0, (this.width - this.viewWidth) / 2);
    }
}

function clamp(value: number, max: number): number {
    return Math.min(Math.max(value, -max), max);
}
