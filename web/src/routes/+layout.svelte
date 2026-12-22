<script lang="ts">
	import '../app.css';

	let { children } = $props();
</script>

<header>
	<a href="/">Papfit</a>
</header>
<main>{@render children()}</main>
<footer><a href="/status">Server status</a></footer>

<style>
	header,
	main,
	footer {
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

	footer {
		padding-bottom: calc(2rem + env(safe-area-inset-bottom));
		text-align: center;
	}

	footer a {
		color: var(--text-muted);
		font-size: 0.875rem;
	}
</style>
