<script lang="ts">
    import ChapterSkeletons from "./ChapterSkeletons.svelte";
    import Skeleton from "./Skeleton.svelte";
</script>

<!-- Two parts, for the same grid as the real thing. -->
<Skeleton label="Loading manga">
    <div class="flex gap-8 lg:gap-14 xl:flex-col xl:gap-8">
        <div class="aspect-5/7 w-56 shrink-0 self-start rounded-sm bg-surface-container-high lg:w-80 xl:w-full"></div>
        <div class="min-w-0 flex-1">
            <div class="h-10 w-4/5 rounded-xs bg-surface-container-high lg:h-12"></div>
            <div class="mt-4 h-5 w-2/5 rounded-xs bg-surface-container-high"></div>
            <div class="mt-6 h-7 w-24 rounded-xs bg-surface-container-high"></div>
            <div class="mt-8 max-w-prose space-y-3">
                <div class="h-4 rounded-xs bg-surface-container-high"></div>
                <div class="h-4 rounded-xs bg-surface-container-high"></div>
                <div class="h-4 w-11/12 rounded-xs bg-surface-container-high"></div>
                <div class="h-4 w-3/5 rounded-xs bg-surface-container-high"></div>
            </div>
        </div>
    </div>
</Skeleton>
<section class="min-w-0">
    <h2 class="mb-4 flex min-h-10 items-center text-2xl font-black">Chapters</h2>
    <ChapterSkeletons/>
</section>
