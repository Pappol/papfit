<script lang="ts">
	import '../app.css';
	import { refreshDevice } from '#lib/push.ts';

	let { children } = $props();

	let notificationsLost = $state(false);

	// Problems here must not get in the way of the page, and the next start tries again.
	refreshDevice().then(
		(lost) => (notificationsLost = lost),
		() => {}
	);
</script>

<header>
	<a href="/">Papfit</a>
</header>
{#if notificationsLost}
	<p class="notice" role="status">
		Notifications stopped working on this device.
		<a href="/notifications" onclick={() => (notificationsLost = false)}>Turn them on again</a>
	</p>
{/if}
<main>{@render children()}</main>
<footer>
	<a href="/notifications">Notifications</a>
	<a href="/status">Server status</a>
</footer>

<style>
	header,
	main,
	footer,
	.notice {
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
		margin-inline: 0.75rem;
		color: var(--text-muted);
		font-size: 0.875rem;
	}

	.notice a {
		color: var(--accent);
	}
</style>
