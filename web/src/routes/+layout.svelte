<script lang="ts">
	import '@fontsource/poppins/latin-400.css';
	import '@fontsource/poppins/latin-500.css';
	import '@fontsource/poppins/latin-600.css';
	import '@fontsource-variable/lora/wght.css';
	import '../app.css';
	import { onNavigate } from '$app/navigation';
	import { page } from '$app/state';
	import type { ComponentProps } from 'svelte';
	import { clock } from '#lib/clock.svelte.ts';
	import Icon from '#lib/Icon.svelte';
	import { refreshDevice } from '#lib/push.ts';
	import { source } from '#lib/source.svelte.ts';
	import Views from '#lib/Views.svelte';

	type Tab = {
		path: string;
		name: string;
		icon: ComponentProps<typeof Icon>['name'];
		/** Shown at the top of its pages. */
		views?: { path: string; name: string }[];
		/** A page of this tab whose address does not start with the tab's own. */
		other?: string;
	};

	const TABS: Tab[] = [
		{ path: '/', name: 'Oggi', icon: 'today', other: '/day' },
		{
			path: '/plan',
			name: 'Pasti',
			icon: 'plan',
			views: [
				{ path: '/plan', name: 'Settimana' },
				{ path: '/shopping', name: 'Spesa' },
				{ path: '/plan/calories', name: 'Calorie' }
			]
		},
		{
			path: '/training',
			name: 'Attività',
			icon: 'training',
			views: [
				{ path: '/training', name: 'Settimana' },
				{ path: '/training/plan', name: 'Piano' }
			]
		},
		{
			path: '/weight',
			name: 'Progressi',
			icon: 'weight',
			views: [
				{ path: '/weight', name: 'Peso' },
				{ path: '/sleep', name: 'Sonno' },
				{ path: '/report', name: 'Report' },
				{ path: '/patterns', name: 'Abitudini' }
			]
		},
		{
			path: '/status',
			name: 'Impostazioni',
			icon: 'settings',
			other: '/notifications'
		}
	];

	const isOpen = (path: string) => page.url.pathname === path;
	const contains = (path: string) => isOpen(path) || page.url.pathname.startsWith(`${path}/`);
	/** The tab that the open page belongs to. */
	const tab = $derived(
		TABS.find(({ path, views = [], other }) =>
			[path, ...views.map((view) => view.path), other].some((path) => path && contains(path))
		)
	);
	/** Pages one level further down have a link back instead. */
	const showsViews = $derived(tab?.views?.some((view) => isOpen(view.path)));

	let { children } = $props();

	// A page that opens after midnight starts from the new day, even if the app was never put away.
	onNavigate(() => clock.update());

	let notificationsLost = $state(false);

	// Problems here must not get in the way of the page, and the next start tries again.
	refreshDevice().then(
		(lost) => (notificationsLost = lost),
		() => {}
	);
</script>

<nav>
	<strong>Papfit</strong>
	{#each TABS as { path, name, icon } (path)}
		<a href={path} aria-current={isOpen(path) ? 'page' : tab?.path === path ? 'true' : undefined}>
			<Icon name={icon} />
			{name}
		</a>
	{/each}
</nav>
{#if source.isExample}
	<p class="notice" role="status">
		Dati di esempio.
		{#if !isOpen('/status/example')}<a href="/status/example">Torna ai tuoi dati</a>{/if}
	</p>
{/if}
{#if notificationsLost}
	<p class="notice" role="status">
		Le notifiche non funzionano più su questo dispositivo.
		<a href="/notifications" onclick={() => (notificationsLost = false)}>Riattivale</a>
	</p>
{/if}
<main>
	{#if tab?.views && showsViews}<Views label={tab.name} views={tab.views} />{/if}
	{@render children()}
</main>

<style>
	nav,
	main,
	.notice {
		box-sizing: border-box;
		max-width: 66rem;
		margin-inline: auto;
		padding-inline: max(1.25rem, env(safe-area-inset-left)) max(1.25rem, env(safe-area-inset-right));
	}

	main {
		padding-block: calc(1.5rem + env(safe-area-inset-top))
			calc(5.25rem + env(safe-area-inset-bottom));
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
		/* The longest name has to fit a fifth of the narrowest phone. */
		font-size: min(0.6875rem, 3vw);
		text-decoration: none;
	}

	nav a[aria-current] {
		color: var(--secondary);
		font-weight: 500;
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
			padding-block: 2.5rem 4rem;
		}
	}
</style>
