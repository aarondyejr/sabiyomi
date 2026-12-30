<script lang="ts">
    import type {MangaSummary} from "./api.ts";
    import Cover from "./Cover.svelte";

    interface CardProps {
        manga: MangaSummary
    }

    let {manga}: CardProps = $props()
</script>

<a class="group block outline-none"
   href={`/manga/${manga.id}`}>
    <div class="relative aspect-5/7 overflow-hidden rounded-sm bg-surface-container-high shadow-lg shadow-black/40 group-focus-visible:outline-2 group-focus-visible:outline-offset-4 group-focus-visible:outline-primary">
        <Cover {manga}/>
    </div>
    <span class="mt-3 line-clamp-2 leading-snug font-bold group-hover:text-primary">{manga.title}</span>
    <span class="mt-0.5 block truncate text-sm text-on-surface-variant">{manga.authors.join(', ')}</span>
</a>