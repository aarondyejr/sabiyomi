<script lang="ts">
    import type {Snippet} from "svelte";

    interface SkeletonProps {
        /** What's loading, for screen readers. */
        label: string
        class?: string
        children: Snippet
    }

    const {label, class: className, children}: SkeletonProps = $props();
</script>

<!-- Waits a moment before it shows, so quick loads don't flash. -->
<div class={["animate-[fade-in_200ms_150ms_both]", className]} role="status">
    <span class="sr-only">{label}</span>
    <div aria-hidden="true" class="animate-pulse motion-reduce:animate-none">
        {@render children()}
    </div>
</div>
