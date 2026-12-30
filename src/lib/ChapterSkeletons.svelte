<script lang="ts">
    import Skeleton from "./Skeleton.svelte";

    const WIDTHS = ["w-48", "w-64", "w-40", "w-56", "w-72", "w-44", "w-60", "w-52"];
</script>

<Skeleton label="Loading chapters">
    <div class="divide-y divide-outline-variant border-y border-outline-variant">
        {#each WIDTHS as width (width)}
            <div class="flex h-18 items-center gap-5 px-3">
                <div class="w-14 shrink-0">
                    <div class="h-5 w-8 rounded-xs bg-surface-container-high"></div>
                </div>
                <div class="min-w-0 flex-1">
                    <div class={["h-4 max-w-full rounded-xs bg-surface-container-high", width]}></div>
                    <div class="mt-2 h-3.5 w-28 rounded-xs bg-surface-container-high"></div>
                </div>
                <div class="h-3.5 w-16 rounded-xs bg-surface-container-high"></div>
            </div>
        {/each}
    </div>
</Skeleton>
