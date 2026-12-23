<script lang="ts">
	import Icon from '#lib/Icon.svelte';

	/** A whole line that opens another page. */
	let {
		href,
		name,
		value,
		highlighted = false
	}: {
		href: string;
		name: string;
		value?: string;
		/** For something new that the user can decide on. */
		highlighted?: boolean;
	} = $props();
</script>

<a {href} class={{ highlighted }}>
	<span class="name">{name}</span>
	{#if value}<span class="muted">{value}</span>{/if}
	<Icon name="right" size={18} />
</a>

<style>
	a {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-height: 3.25rem;
		text-decoration: none;
	}

	.name {
		flex: 1;
		font-weight: 500;
	}

	.highlighted {
		padding: 0.5rem 0.875rem;
		border-radius: 0.625rem;
		background: var(--subtle);
	}

	a :global(svg) {
		color: var(--text-muted);
	}
</style>
