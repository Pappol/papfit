<script lang="ts">
	import { page } from '$app/state';

	/** The pages behind one tab. The name of the open one is also its title. */
	let { label, views }: { label: string; views: readonly { path: string; name: string }[] } =
		$props();

	let nav = $state<HTMLElement>();

	/** Brings the name of the open page into view where the row is wider than the screen. */
	$effect(() => {
		const open = nav?.querySelector<HTMLElement>(`[href="${page.url.pathname}"]`);
		if (nav && open) nav.scrollLeft = open.offsetLeft - (nav.clientWidth - open.offsetWidth) / 2;
	});
</script>

<nav bind:this={nav} aria-label={label}>
	{#each views as { path, name } (path)}
		<a href={path} aria-current={page.url.pathname === path ? 'page' : undefined}>{name}</a>
	{/each}
</nav>

<style>
	/* Larger text can need more room than a phone has, and then the row scrolls sideways. */
	nav {
		position: relative;
		display: flex;
		gap: 1.5rem;
		margin-bottom: 1.75rem;
		overflow-x: auto;
		box-shadow: inset 0 -1px var(--border);
		scrollbar-width: none;
	}

	a {
		flex: none;
		box-sizing: border-box;
		min-width: 2.75rem;
		border-bottom: 2px solid transparent;
		color: var(--text-muted);
		line-height: 2.75rem;
		text-align: center;
		text-decoration: none;
	}

	a[aria-current] {
		border-color: var(--secondary);
		color: var(--text);
		font-weight: 600;
	}

	a:focus-visible {
		outline-offset: -2px;
	}
</style>
