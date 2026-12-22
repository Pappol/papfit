<script lang="ts">
	import '../app.css';

	let { children } = $props();
</script>

<header>
	<a href="/">Papfit</a>
</header>
<main>{@render children()}</main>

<style>
	header,
	main {
		max-width: 40rem;
		margin-inline: auto;
		padding-inline: max(1rem, env(safe-area-inset-left)) max(1rem, env(safe-area-inset-right));
	}

	header {
		padding-top: calc(1rem + env(safe-area-inset-top));
	}

	header a {
		color: var(--accent);
		font-size: 1.25rem;
		font-weight: 700;
		text-decoration: none;
	}

	main {
		padding-bottom: calc(2rem + env(safe-area-inset-bottom));
	}
</style>
