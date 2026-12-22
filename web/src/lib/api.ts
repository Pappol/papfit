export type Health = {
	healthy: boolean;
	version: string;
	last_backup_at: string | null;
	backup_overdue: boolean;
};

export async function getHealth(): Promise<Health> {
	const response = await fetch('/api/v1/health', { signal: AbortSignal.timeout(10_000) });
	// An unhealthy server answers 503 but still sends its report.
	if (!response.ok && response.status !== 503) {
		throw new Error(`The server answered ${response.status}`);
	}
	return response.json();
}
