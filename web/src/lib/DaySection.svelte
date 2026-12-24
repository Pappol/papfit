<script lang="ts">
	import type { Snippet } from 'svelte';
	import Icon from '#lib/Icon.svelte';

	/** One of the things to log on a day. All of it opens the page where that happens. */
	let {
		href,
		name,
		done = false,
		children
	}: { href: string; name: string; done?: boolean; children: Snippet } = $props();
</script>

<a {href}>
	<div>
		<h2>{name}</h2>
		{@render children()}
	</div>
	<span class={['sign', { done }]}><Icon name={done ? 'check' : 'plus'} /></span>
</a>

<style>
	a {
		display: flex;
		align-items: center;
		gap: 1.25rem;
		min-height: 3.25rem;
		padding-block: 0.75rem;
		border-top: 1px solid var(--border);
		text-decoration: none;
		-webkit-tap-highlight-color: transparent;
	}

	a:active {
		opacity: 0.75;
	}

	div {
		flex: 1;
		min-width: 0;
	}

	h2 {
		margin-bottom: 0;
		font-size: 1.125rem;
	}

	.sign {
		flex: none;
		display: grid;
		place-items: center;
		width: 2.75rem;
		height: 2.75rem;
		border-radius: 50%;
		background: var(--secondary);
		color: var(--background);
	}

	.done {
		background: var(--green);
	}
</style>
