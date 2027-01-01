<script lang="ts">
    import {getVersion} from "@tauri-apps/api/app";
    import {Button, Icon} from "sv5ui";
    import type {Snippet} from "svelte";
    import {describeError, toAppError} from "./errors.ts";
    import Message from "./Message.svelte";

    interface ErrorViewProps {
        error: unknown
        onretry?: () => void
        /** Replaces the usual text for this kind of error. */
        text?: string
        /** For part of a page, instead of the whole thing. */
        compact?: boolean
        /** More buttons, next to "Try again". */
        children?: Snippet
    }

    const {error, onretry, text, compact = false, children}: ErrorViewProps = $props();

    const appError = $derived(toAppError(error));
    const description = $derived(describeError(appError));

    let copied = $state(false);

    async function copy() {
        const version = await getVersion();
        await navigator.clipboard.writeText(`Sabiyomi ${version}\n${appError.kind}: ${appError.message}`);
        copied = true;
        setTimeout(() => copied = false, 2000);
    }
</script>

<svelte:window ononline={() => appError.kind === "offline" && onretry?.()}/>

<div class="w-full px-4" role="alert">
    <Message {compact} icon={description.icon} text={text ?? description.text} title={description.title}>
        {#if onretry || children}
            <div class="mt-6 flex flex-wrap justify-center gap-3">
                {#if onretry}
                    <Button label="Try again" leadingIcon="lucide:rotate-cw" onclick={onretry}
                            size={compact ? "md" : "lg"}/>
                {/if}
                {@render children?.()}
            </div>
        {/if}

        <details class="group mt-8 w-full text-sm">
            <summary class="mx-auto flex w-fit cursor-pointer list-none items-center gap-1.5 rounded-sm px-2 py-1 text-on-surface-variant hover:text-on-surface focus-visible:outline-2 focus-visible:outline-secondary">
                Technical details
                <Icon class="transition-transform group-open:rotate-180 motion-reduce:transition-none"
                      name="lucide:chevron-down" size={16}/>
            </summary>
            <pre class="mt-3 max-h-48 overflow-auto rounded-md bg-surface-container p-4 text-left font-mono text-xs leading-relaxed wrap-anywhere whitespace-pre-wrap text-on-surface-variant select-text">{appError.message}</pre>
            <div class="mt-3 flex justify-center gap-2">
                <Button color="secondary" label={copied ? "Copied" : "Copy"}
                        leadingIcon={copied ? "lucide:check" : "lucide:copy"} onclick={copy} size="sm"
                        variant="ghost"/>
                <Button color="secondary" href="https://github.com/aarondyejr/sabiyomi/issues/new?template=bug_report.yml" label="Report a problem"
                        leadingIcon="lucide:external-link" size="sm" variant="ghost"/>
            </div>
        </details>
    </Message>
</div>
