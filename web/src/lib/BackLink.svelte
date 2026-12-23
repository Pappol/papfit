<script lang="ts">
	import Icon from '#lib/Icon.svelte';

	/** Goes up from a page that no tab names. A Home Screen app has no back button. */
	let { href, name }: { href: string; name: string } = $props();
</script>

<a {href} aria-label="Torna a {name}"><Icon name="left" size={18} />{name}</a>

<style>
	a {
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
		min-height: 2.75rem;
		margin-left: -0.25rem;
		color: var(--text-muted);
		text-decoration: none;
	}
</style>
