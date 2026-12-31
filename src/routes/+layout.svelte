<script lang="ts">
    import './layout.css';
    import {icons} from '@iconify-json/lucide'
    import {addCollection} from '@iconify/svelte'

    import {getVersion} from "@tauri-apps/api/app";
    import {Button, Header, Icon, Input} from 'sv5ui';
    import {newerVersion} from "../lib/api.ts";
    import Cover from "../lib/Cover.svelte";
    import {describeError} from "../lib/errors.ts";
    import Skeleton from "../lib/Skeleton.svelte";
    import {summarize} from "../lib/description.ts";
    import {Suggestions} from "../lib/search.svelte.ts";
    import {goto} from "$app/navigation";
    import {page} from "$app/state";
    import {onMount} from "svelte";

    let menuOpen = $state(false)

    addCollection(icons)

    const suggestions = new Suggestions();

    // Nothing to show until you've typed something.
    const menuFilled = $derived(
        suggestions.results.length > 0 || suggestions.loading || suggestions.noMatches || suggestions.error !== null
    );

    const {children} = $props();

    let version = $state<string | null>(null);
    let update = $state<string | null>(null);

    // Not worth bothering anyone about if either one fails.
    onMount(() => {
        getVersion().then((current) => version = current).catch(console.error);
        newerVersion().then((newer) => update = newer).catch(console.error);
    });

    // Counted from launch, so loading time isn't added on top.
    const SPLASH_MS = 2800;

    onMount(() => {
        const splash = document.getElementById("splash");
        if (!splash) return;

        setTimeout(() => {
            splash.classList.add("done");
            setTimeout(() => splash.remove(), 350);
        }, Math.max(0, SPLASH_MS - performance.now()));
    });
</script>

<Header title="Sabiyomi" to="/"
        ui={{container: "max-w-none", left: "flex-1 gap-4", center: "flex", right: "flex-1"}}>
    {#snippet left()}
        <Button href="/" color="secondary" leadingIcon="lucide:library" label="Library" variant="ghost"
                active={page.url.pathname === "/"} activeVariant="soft"/>
    {/snippet}

    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <form class="relative w-56 transition-[width] duration-200 ease-out focus-within:w-[min(40rem,50vw)] motion-reduce:transition-none"
          onfocusin={() => menuOpen = true}
          onfocusout={(e) => {
              if (!e.currentTarget.contains(e.relatedTarget as Node | null)) menuOpen = false
          }} oninput={() => menuOpen = true} onkeydown={(e) => {
              if (e.key === "Escape") {
                  menuOpen = false
                  suggestions.clear();
                  (document.activeElement as HTMLElement | null)?.blur()
              }
          }} onsubmit={(event: SubmitEvent & { currentTarget: HTMLFormElement }) => {
        event.preventDefault()

        const formData = new FormData(event.currentTarget);
        const search = formData.get('search')

        if (typeof search !== 'string') return;

        if (search.trim().length == 0) return;

        suggestions.clear()

        menuOpen = false;

        (document.activeElement as HTMLElement | null)?.blur();

        goto(`/search?q=${encodeURIComponent(search)}`)
    }}>
        <Input aria-label="Search MangaDex" autocomplete="off" bind:value={suggestions.query} color="secondary"
               leadingIcon="lucide:search"
               name="search"
               placeholder="Search MangaDex"
               spellcheck="false"
               ui={{base: "focus:ring-1 focus:ring-outline"}}
               variant="soft"/>

        {#if menuOpen && menuFilled}
            <div class="absolute inset-x-0 top-full mt-2 max-h-[calc(100dvh-5rem)] overflow-y-auto rounded-md bg-surface-container-high shadow-xl shadow-black/50 ring ring-outline-variant">
                {#if suggestions.results.length > 0}
                    <ul class="py-1">
                        {#each suggestions.results as result (result.id)}
                            <li>
                                <a onclick={() => {
                                     menuOpen = false
                                     suggestions.clear()
                                }}
                                   class="flex gap-4 px-4 py-3 hover:bg-surface-container-highest focus-visible:bg-surface-container-highest focus-visible:outline-none"
                                   href={`/manga/${result.id}`}>
                                    <span class="block aspect-5/7 w-16 shrink-0 self-start overflow-hidden rounded-xs bg-surface-container">
                                        <Cover manga={result} size="small"/>
                                    </span>
                                    <span class="min-w-0 flex-1">
                                        <span class="flex items-baseline gap-3">
                                            <span class="min-w-0 flex-1 truncate font-bold">{result.title}</span>
                                            <span class="shrink-0 text-xs text-on-surface-variant capitalize">{result.status}</span>
                                        </span>
                                        <span class="block truncate text-sm text-on-surface-variant">{result.authors.join(', ')}</span>
                                        {#if result.description}
                                            <span class="mt-1.5 line-clamp-2 text-xs leading-relaxed text-on-surface-variant">{summarize(result.description)}</span>
                                        {/if}
                                    </span>
                                </a>
                            </li>
                        {/each}
                    </ul>
                    <button type="submit"
                            class="flex w-full cursor-pointer items-center justify-between border-t border-outline-variant px-4 py-3 text-left text-sm text-on-surface-variant hover:bg-surface-container-highest hover:text-on-surface">
                        See all results
                    </button>
                {:else if suggestions.error}
                    {const {icon, title, text} = $derived(describeError(suggestions.error))}
                    <div class="flex items-center gap-4 px-4 py-4" role="alert">
                        <Icon class="shrink-0 text-on-surface-variant" name={icon} size={24}/>
                        <div class="min-w-0 flex-1 text-sm">
                            <p class="font-bold">{title}</p>
                            <p class="mt-0.5 text-on-surface-variant">{text}</p>
                        </div>
                        <!-- Keeps the focus in the box, or the menu would close. -->
                        <Button color="secondary" label="Try again" onclick={() => suggestions.retry()}
                                onmousedown={(e: MouseEvent) => e.preventDefault()} size="sm" type="button"
                                variant="soft"/>
                    </div>
                {:else if suggestions.loading}
                    <Skeleton label="Searching">
                        <div class="py-1">
                            {#each {length: 3}, i (i)}
                                <div class="flex gap-4 px-4 py-3">
                                    <div class="aspect-5/7 w-16 shrink-0 rounded-xs bg-surface-container-highest"></div>
                                    <div class="flex-1">
                                        <div class="mt-1 h-4 w-3/5 rounded-xs bg-surface-container-highest"></div>
                                        <div class="mt-2 h-3.5 w-2/5 rounded-xs bg-surface-container-highest"></div>
                                        <div class="mt-3 h-3 rounded-xs bg-surface-container-highest"></div>
                                    </div>
                                </div>
                            {/each}
                        </div>
                    </Skeleton>
                {:else}
                    <p class="px-4 py-5 text-sm text-on-surface-variant" role="status">
                        Nothing found for “{suggestions.query.trim()}”
                    </p>
                {/if}
            </div>
        {/if}
    </form>

    {#snippet right()}
        {#if update}
            <Button color="secondary" href="https://github.com/aarondyejr/sabiyomi/releases/latest"
                    label={`Get ${update}`} leadingIcon="lucide:circle-arrow-up"
                    title={`Version ${update} is out`} variant="ghost"/>
        {/if}
    {/snippet}
</Header>

<main class="flex-1">
    {@render children()}
</main>

<footer class="flex flex-wrap justify-between gap-x-8 gap-y-2 border-t border-outline-variant px-4 py-5 text-sm text-on-surface-variant sm:px-6 lg:px-8">
    <p>Manga from <a class="text-on-surface underline underline-offset-4 hover:text-primary" href="https://mangadex.org"
                  rel="noreferrer" target="_blank">MangaDex</a>, translated by the groups named on each chapter.
    Sabiyomi isn't affiliated with MangaDex.</p>
    {#if version}
        <p class="tabular-nums select-text">Version {version}</p>
    {/if}
</footer>
