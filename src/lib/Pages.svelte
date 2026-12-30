<script lang="ts">
    import {Pagination} from "sv5ui";
    import PageJump from "./PageJump.svelte";

    interface PagesProps {
        page: number
        perPage: number
        total: number
        onchange: (page: number) => void
        /** Like "chapters". Leave it out to only show the buttons. */
        label?: string
    }

    const {page, perPage, total, onchange, label}: PagesProps = $props();
</script>

{#if total > perPage}
    <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-2">
        <p class="text-sm text-on-surface-variant tabular-nums">
            {#if label}
                {(page - 1) * perPage + 1} to {Math.min(page * perPage, total)} of {total} {label}
            {/if}
        </p>
        <Pagination activeColor="secondary" activeVariant="soft" color="secondary" itemsPerPage={perPage}
                    onPageChange={onchange} {page} {total} ui={{ellipsis: "pointer-events-auto w-auto"}}>
            {#snippet ellipsisSlot()}
                <PageJump lastPage={Math.ceil(total / perPage)} {onchange}/>
            {/snippet}
        </Pagination>
    </div>
{/if}
