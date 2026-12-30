<script lang="ts">
    import {Button, Icon} from "sv5ui";
    import {describeError, toAppError} from "./errors.ts";

    interface ErrorNoticeProps {
        error: unknown
        /** What it means for what's on the screen. */
        text: string
        onretry: () => void
    }

    const {error, text, onretry}: ErrorNoticeProps = $props();

    const appError = $derived(toAppError(error));
    const description = $derived(describeError(appError));
</script>

<svelte:window ononline={() => appError.kind === "offline" && onretry()}/>

<!-- For when there's still something to show. ErrorView is for when there isn't. -->
<div class="flex items-center gap-4 rounded-md bg-surface-container px-4 py-3" role="status">
    <Icon class="shrink-0 text-on-surface-variant" name={description.icon} size={20}/>
    <p class="min-w-0 flex-1 text-sm">
        <span class="font-bold">{description.title}.</span>
        <span class="text-on-surface-variant">{text}</span>
    </p>
    <Button color="secondary" label="Try again" onclick={onretry} size="sm" variant="soft"/>
</div>
