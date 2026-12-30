<script lang="ts">
    import Skeleton from "./Skeleton.svelte";

    const {count, label}: { count: number, label: string } = $props();
</script>

<Skeleton {label}>
    <div class="grid grid-cols-[repeat(auto-fill,minmax(10.5rem,1fr))] gap-x-5 gap-y-8">
        {#each {length: count}, i (i)}
            <div>
                <div class="aspect-5/7 rounded-sm bg-surface-container-high"></div>
                <div class="mt-3 h-4 w-4/5 rounded-xs bg-surface-container-high"></div>
                <div class="mt-2 h-3.5 w-1/2 rounded-xs bg-surface-container-high"></div>
            </div>
        {/each}
    </div>
</Skeleton>
