<script lang="ts">
    import {page} from "$app/state";
    import {Button} from "sv5ui";
    import ErrorView from "../lib/ErrorView.svelte";
    import Message from "../lib/Message.svelte";
</script>

{#snippet home(main: boolean)}
    <Button color={main ? "primary" : "secondary"} href="/" label="Back to library" leadingIcon="lucide:library"
            size="lg" variant={main ? "solid" : "soft"}/>
{/snippet}

{#if page.status === 404}
    <Message icon="lucide:search-x" text="The link may be old or mistyped." title="This page doesn't exist">
        <div class="mt-6">{@render home(true)}</div>
    </Message>
{:else}
    <ErrorView error={page.error?.message ?? "Unknown error"} onretry={() => location.reload()}>
        {@render home(false)}
    </ErrorView>
{/if}
