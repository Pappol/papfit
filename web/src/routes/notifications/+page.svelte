<script lang="ts">
	import {
		errorMessage,
		getNotifications,
		sendTestNotification,
		type Notifications
	} from '#lib/api.ts';
	import { currentSubscription, support, turnOff, turnOn } from '#lib/push.ts';
	import ReminderForm from '#lib/ReminderForm.svelte';

	const supported = support();

	let notifications = $state.raw<Notifications>();
	let subscription = $state.raw<PushSubscription | null>(null);
	let busy = $state(false);
	let error = $state('');
	let message = $state('');

	async function run(action: () => Promise<void>) {
		busy = true;
		error = message = '';
		try {
			await action();
		} catch (problem) {
			error = errorMessage(problem);
		} finally {
			busy = false;
		}
	}

	const load = () =>
		run(async () => {
			subscription = await currentSubscription();
			notifications = await getNotifications();
		});

	const enable = () =>
		run(async () => {
			subscription = await turnOn();
			if (!subscription) {
				error =
					'Notifications are blocked. Allow them for Papfit in the settings of this device, then try again.';
			}
		});

	const disable = () =>
		run(async () => {
			if (subscription) await turnOff(subscription);
			subscription = null;
		});

	const test = () =>
		run(async () => {
			if (!subscription) return;
			await sendTestNotification(subscription.endpoint);
			message = 'Sent. It should arrive within a few seconds.';
		});

	load();
</script>

<svelte:head><title>Notifications · Papfit</title></svelte:head>

<h1>Notifications</h1>

<section>
	<h2>This device</h2>
	{#if supported === 'needs-home-screen'}
		<p>To get notifications, open Papfit from the Home Screen:</p>
		<ol>
			<li>In Safari, tap <strong>Share</strong>, then <strong>Add to Home Screen</strong>.</li>
			<li>Open Papfit from its new icon and come back to this page.</li>
		</ol>
	{:else if supported === 'unsupported'}
		<p>
			This browser can't show notifications here. They need a secure address, such as the one from
			Tailscale that starts with https.
		</p>
	{:else if subscription}
		<p>Notifications are on.</p>
		<div class="buttons">
			<button class="primary" disabled={busy} onclick={test}>Send a test</button>
			<button disabled={busy} onclick={disable}>Turn off</button>
		</div>
	{:else}
		<p>Notifications are off.</p>
		<button class="primary" disabled={busy} onclick={enable}>Turn on</button>
	{/if}
	{#if error}
		<p class="danger" role="alert">{error}</p>
	{:else if message}
		<p class="muted" role="status">{message}</p>
	{/if}
</section>

{#each notifications?.reminders ?? [] as reminder (reminder.kind)}
	<section>
		<h2>{reminder.kind === 'weigh_in' ? 'Weigh-in' : 'Meals'}</h2>
		<ReminderForm {reminder} />
	</section>
{/each}

<style>
	.buttons {
		display: flex;
		gap: 0.75rem;
	}

	.buttons button:not(.primary) {
		border: 0;
		background: none;
		color: var(--accent);
		font: inherit;
	}

	ol {
		padding-left: 1.25rem;
	}
</style>
