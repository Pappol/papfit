export type Health = {
	healthy: boolean;
	version: string;
	last_backup_at: string | null;
	backup_overdue: boolean;
};

export type WeighIn = { day: string; kg: number; trend_kg: number };

export type Goal = { height_cm: number; target_kg: number };

export type Milestone = {
	lost_kg: number;
	kg: number;
	is_goal: boolean;
	reached_on: string | null;
};

export type Weight = {
	weigh_ins: WeighIn[];
	goal: Goal | null;
	weekly_change_kg: number | null;
	goal_forecast: string | null;
	milestones: Milestone[];
};

export type Schedule = {
	enabled: boolean;
	/** Local time, such as 07:30. */
	time: string;
	/** Monday is 1 and Sunday is 7. */
	weekdays: number[];
};

export type Reminder = Schedule & { kind: 'weigh_in' };

export type Notifications = { public_key: string; reminders: Reminder[] };

export type Device = {
	endpoint: string;
	p256dh: string;
	auth: string;
	app_url: string;
	timezone: string;
};

/** An error whose message can be shown to the user. */
export class ApiError extends Error {}

async function request(method: string, path: string, body?: unknown): Promise<Response> {
	try {
		return await fetch(`/api/v1${path}`, {
			method,
			headers: body === undefined ? undefined : { 'content-type': 'application/json' },
			body: body === undefined ? undefined : JSON.stringify(body),
			signal: AbortSignal.timeout(10_000)
		});
	} catch {
		throw new ApiError("Can't reach the server. Check that Tailscale is connected.");
	}
}

async function send(method: string, path: string, body?: unknown): Promise<Response> {
	const response = await request(method, path, body);
	if (response.ok) return response;
	const problem = await response.json().catch(() => null);
	throw new ApiError(problem?.error ?? `The server answered with error ${response.status}.`);
}

export async function getHealth(): Promise<Health> {
	const response = await request('GET', '/health');
	// An unhealthy server answers 503 but still sends its report.
	if (!response.ok && response.status !== 503) {
		throw new ApiError(`The server answered with error ${response.status}.`);
	}
	return response.json();
}

export async function getWeight(): Promise<Weight> {
	return (await send('GET', '/weight')).json();
}

export async function saveWeighIn(day: string, kg: number) {
	await send('PUT', `/weight/${day}`, { kg });
}

export async function deleteWeighIn(day: string) {
	await send('DELETE', `/weight/${day}`);
}

export async function saveGoal(goal: Goal) {
	await send('PUT', '/goal', goal);
}

export async function getNotifications(): Promise<Notifications> {
	return (await send('GET', '/notifications')).json();
}

export async function saveDevice(device: Device) {
	await send('PUT', '/notifications/device', device);
}

export async function deleteDevice(endpoint: string) {
	await send('DELETE', '/notifications/device', { endpoint });
}

export async function sendTestNotification(endpoint: string) {
	await send('POST', '/notifications/test', { endpoint });
}

export async function saveReminder(kind: Reminder['kind'], schedule: Schedule) {
	await send('PUT', `/notifications/reminders/${kind}`, schedule);
}

export function errorMessage(problem: unknown): string {
	return problem instanceof ApiError ? problem.message : 'Something went wrong.';
}
