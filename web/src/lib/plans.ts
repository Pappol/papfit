import type { DietPlan, TrainingStatus } from '#lib/api.ts';

/** Smaller differences are not worth new portions after every weigh-in. */
const ADJUST_FROM_KCAL = 50;

/** Whether the needs moved away from the standard plan. An AI review sets its own target. */
export const isOutdated = ({ plan, needs }: DietPlan) =>
	plan !== null &&
	!plan.reason &&
	needs !== null &&
	Math.abs(plan.target_kcal - needs.target_kcal) >= ADJUST_FROM_KCAL;

/** Whether the standard plan was made for the other half of the year. */
export const isNewSeason = ({ plan, season }: TrainingStatus) =>
	plan !== null && !plan.reason && plan.season !== season;
