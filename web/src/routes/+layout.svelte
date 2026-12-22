<script lang="ts">
	import '../app.css';
	import { page } from '$app/state';
	import { refreshDevice } from '#lib/push.ts';

	const PAGES = [
		{ path: '/', name: 'Today' },
		{ path: '/plan', name: 'Meal plan' },
		{ path: '/weight', name: 'Weight' }
	];

	let { children } = $props();

	let notificationsLost = $state(false);

	// Problems here must not get in the way of the page, and the next start tries again.
	refreshDevice().then(
		(lost) => (notificationsLost = lost),
		() => {}
	);
</script>

<header>
	<strong>Papfit</strong>
	<nav>
		{#each PAGES as { path, name } (path)}
			<a href={path} aria-current={page.url.pathname === path ? 'page' : undefined}>{name}</a>
		{/each}
	</nav>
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

	header strong {
		color: var(--accent);
		font-size: 1.25rem;
	}

	nav {
		display: flex;
		gap: 1.5rem;
		border-bottom: 1px solid var(--border);
	}

	nav a {
		min-height: 2.75rem;
		border-bottom: 2px solid transparent;
		color: var(--text-muted);
		line-height: 2.75rem;
		text-decoration: none;
	}

	nav a[aria-current] {
		border-color: var(--accent);
		color: var(--text);
		font-weight: 600;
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
