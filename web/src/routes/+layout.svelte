<script lang="ts">
	import '@fontsource/poppins/latin-400.css';
	import '@fontsource/poppins/latin-500.css';
	import '@fontsource/poppins/latin-600.css';
	import '@fontsource-variable/lora/wght.css';
	import '../app.css';
	import { page } from '$app/state';
	import Icon from '#lib/Icon.svelte';
	import { refreshDevice } from '#lib/push.ts';
	import { source } from '#lib/source.svelte.ts';

	const PAGES = [
		{ path: '/', name: 'Oggi', icon: 'today' },
		{ path: '/plan', name: 'Pasti', icon: 'plan' },
		{ path: '/training', name: 'Attività', icon: 'training' },
		{ path: '/weight', name: 'Peso', icon: 'weight' },
		{ path: '/notifications', name: 'Promemoria', icon: 'bell' }
	] as const;

	let { children } = $props();

	let notificationsLost = $state(false);

	// Problems here must not get in the way of the page, and the next start tries again.
	refreshDevice().then(
		(lost) => (notificationsLost = lost),
		() => {}
	);
</script>

<nav>
	<strong>Papfit</strong>
	{#each PAGES as { path, name, icon } (path)}
		<a href={path} aria-current={page.url.pathname === path ? 'page' : undefined}>
			<Icon name={icon} />
			{name}
		</a>
	{/each}
</nav>
{#if source.isExample}
	<p class="notice" role="status">
		Dati di esempio.
		{#if page.url.pathname !== '/status'}<a href="/status">Torna ai tuoi dati</a>{/if}
	</p>
{/if}
{#if notificationsLost}
	<p class="notice" role="status">
		Le notifiche non funzionano più su questo dispositivo.
		<a href="/notifications" onclick={() => (notificationsLost = false)}>Riattivale</a>
	</p>
{/if}
<main>{@render children()}</main>
<footer>
	{#if page.url.pathname !== '/status'}<a href="/status">Impostazioni</a>{/if}
</footer>

<style>
	nav,
	main,
	footer,
	.notice {
		box-sizing: border-box;
		max-width: 66rem;
		margin-inline: auto;
		padding-inline: max(1.25rem, env(safe-area-inset-left)) max(1.25rem, env(safe-area-inset-right));
	}

	main {
		padding-top: calc(1.5rem + env(safe-area-inset-top));
	}

	.notice {
		padding-top: calc(1rem + env(safe-area-inset-top));
	}

	.notice + .notice {
		padding-top: 0;
	}

	.notice + main {
		padding-top: 1rem;
	}

	/* On a phone the tabs sit at the bottom, within reach of the thumb. */
	nav {
		position: fixed;
		z-index: 1;
		inset: auto 0 0;
		display: grid;
		grid-template-columns: repeat(5, 1fr);
		max-width: none;
		padding-inline: max(0.25rem, env(safe-area-inset-left)) max(0.25rem, env(safe-area-inset-right));
		padding-bottom: env(safe-area-inset-bottom);
		border-top: 1px solid var(--border);
		background: var(--background);
	}

	nav strong {
		display: none;
	}

	nav a {
		display: grid;
		justify-items: center;
		align-content: center;
		gap: 0.125rem;
		min-height: 3.75rem;
		color: var(--text-muted);
		font-size: 0.6875rem;
		text-decoration: none;
	}

	nav a[aria-current] {
		color: var(--secondary);
		font-weight: 500;
	}

	footer {
		padding-block: 1.5rem calc(5.5rem + env(safe-area-inset-bottom));
	}

	footer a {
		display: inline-block;
		min-height: 2.75rem;
		color: var(--text-muted);
		font-size: 0.875rem;
		line-height: 2.75rem;
	}

	@media (min-width: 56rem) {
		nav {
			position: static;
			display: flex;
			align-items: center;
			gap: 2rem;
			max-width: 66rem;
			padding: 1.25rem;
			border: 0;
		}

		nav strong {
			display: block;
			margin-right: auto;
			font-size: 1.125rem;
			font-weight: 600;
			letter-spacing: -0.02em;
		}

		nav a {
			display: block;
			min-height: 2.75rem;
			font-size: 0.9375rem;
			line-height: 2.75rem;
		}

		nav a :global(svg) {
			display: none;
		}

		main {
			padding-top: 2.5rem;
		}

		footer {
			padding-bottom: 2rem;
		}
	}
</style>
