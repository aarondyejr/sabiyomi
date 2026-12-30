<script lang="ts">
    import './layout.css';
    import {icons} from '@iconify-json/lucide'
    import {addCollection} from '@iconify/svelte'

    import {Button, Header, Input} from 'sv5ui';
    import {Suggestions} from "../lib/search.svelte.ts";
    import {goto} from "$app/navigation";

    let menuOpen = $state(false)

    addCollection(icons)

    const suggestions = new Suggestions();

    const {children} = $props();
</script>

<Header title="Sabiyomi" to="/"
        ui={{container: "max-w-none", center: "flex"}}>
    {#snippet left()}
        <Button href="/" color="secondary" leadingIcon="lucide:library" label="Library" variant="ghost">Library</Button>
    {/snippet}

    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <form class="relative w-56 transition-[width] duration-200 ease-out focus-within:w-[min(32rem,55vw)] motion-reduce:transition-none"
          onfocusin={() => menuOpen = true}
          onfocusout={(e) => {
              if (!e.currentTarget.contains(e.relatedTarget as Node | null)) menuOpen = false
          }} oninput={() => menuOpen = true} onkeydown={(e) => {
              if (e.key === "Escape") menuOpen = false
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
        <Input aria-label="Search your manga here" autocomplete="off" bind:value={suggestions.query} color="secondary"
               leadingIcon="lucide:search"
               name="search"
               placeholder="Highschool DxD"
               ui={{base: "focus:ring-1 focus:ring-outline"}}
               variant="soft"/>

        {#if menuOpen && suggestions.results.length > 0}
            <div class="absolute inset-x-0 top-full mt-2 overflow-hidden rounded-md bg-surface-container-high shadow-xl shadow-black/50 ring ring-outline-variant">
                <ul class="py-1">
                    {#each suggestions.results as result (result.id)}
                        <li>
                            <a onclick={() => {
                                 menuOpen = false
                                 suggestions.clear()
                            }}
                               class="block px-3 py-2 hover:bg-surface-container-highest focus-visible:bg-surface-container-highest focus-visible:outline-none"
                               href={`/manga/${result.id}`}>
                                <span class="block truncate text-sm font-bold">{result.title}</span>
                                <span class="block truncate text-xs text-on-surface-variant">{result.authors.join(', ')}</span>
                            </a>
                        </li>
                    {/each}
                </ul>
                <button type="submit"
                        class="flex w-full cursor-pointer items-center justify-between border-t border-outline-variant px-3 py-2.5 text-left text-sm text-on-surface-variant hover:bg-surface-container-highest hover:text-on-surface">
                    See all results
                </button>
            </div>
            <!--            <ul class="absolute inset-x-0 top-full mt-2 overflow-hidden rounded-md bg-surface-container-high shadow-xl shadow-black/50 ring ring-outline-variant">-->
            <!--                {#each suggestions.results as result (result.id)}-->
            <!--                    <li>{result.title}</li>-->
            <!--                {/each}-->
            <!--            </ul>-->
        {/if}
    </form>

    {#snippet right()}
        <Button>Login</Button>
    {/snippet}
</Header>

<!--<header class="sticky top-0 z-20 flex h-16 items-center gap-6 border-b border-outline-variant bg-surface px-6">-->

<!--</header>-->

{@render children()}
