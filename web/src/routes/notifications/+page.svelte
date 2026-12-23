<script lang="ts">
	import {
		ApiError,
		getNotifications,
		sendTestNotification,
		type Notifications
	} from '#lib/api.ts';
	import { currentSubscription, support, turnOff, turnOn } from '#lib/push.ts';
	import Problem from '#lib/Problem.svelte';
	import ReminderForm from '#lib/ReminderForm.svelte';

	import { Task } from '#lib/task.svelte.ts';

	const supported = support();

	let notifications = $state.raw<Notifications>();
	/** Undefined until the browser has answered. */
	let subscription = $state.raw<PushSubscription | null>();
	const task = new Task();
	let message = $state('');

	const load = () =>
		task.run(async () => {
			subscription = await currentSubscription();
			notifications = await getNotifications();
		});

	const enable = () =>
		task.run(async () => {
			subscription = await turnOn();
			if (!subscription) {
				throw new ApiError(
					'Notifications are blocked. Allow them for Papfit in the settings of this device, then try again.'
				);
			}
		});

	const disable = () =>
		task.run(async () => {
			if (subscription) await turnOff(subscription);
			subscription = null;
			message = '';
		});

	const test = () =>
		task.run(async () => {
			message = '';
			if (!subscription) return;
			await sendTestNotification(subscription.endpoint);
			message = 'Sent. It should arrive within a few seconds.';
		});

	load();
</script>

<svelte:head><title>Reminders · Papfit</title></svelte:head>

<Problem {task} />

<div class="columns">
	<section>
		<h1>Reminders</h1>
		<h2>This device</h2>
		{#if supported === 'needs-home-screen'}
			<p class="prose">To get notifications, open Papfit from the Home Screen:</p>
			<ol>
				<li>In Safari, tap <strong>Share</strong>, then <strong>Add to Home Screen</strong>.</li>
				<li>Open Papfit from its new icon and come back to this page.</li>
			</ol>
		{:else if supported === 'unsupported'}
			<p class="prose">
				This browser can't show notifications here. They need a secure address, such as the one from
				Tailscale that starts with https.
			</p>
		{:else if subscription}
			<p>Notifications are on.</p>
			<div class="buttons">
				<button class="primary" disabled={task.busy} onclick={test}>Send a test</button>
				<button class="quiet" disabled={task.busy} onclick={disable}>Turn off</button>
			</div>
		{:else if subscription === undefined}
			<p class="muted">Loading…</p>
		{:else}
			<p>Notifications are off.</p>
			<button class="primary" disabled={task.busy} onclick={enable}>Turn on</button>
		{/if}
		{#if message}
			<p class="muted" role="status">{message}</p>
		{/if}
	</section>

	<div class="reminders">
		{#each notifications?.reminders ?? [] as reminder (reminder.kind)}
			<section>
				<ReminderForm {reminder} />
			</section>
		{/each}
	</div>
</div>

<style>
	.buttons {
		display: flex;
		gap: 1.5rem;
	}

	.buttons + p,
	button + p {
		margin-top: 0.75rem;
	}

	ol {
		margin: 0;
		padding-left: 1.25rem;
	}

	li + li {
		margin-top: 0.5rem;
	}

	/* On a phone the two columns are one list, so the first reminder needs its line too. */
	@media (max-width: 55.99rem) {
		.reminders {
			padding-top: 1.75rem;
			border-top: 1px solid var(--border);
		}
	}
</style>
