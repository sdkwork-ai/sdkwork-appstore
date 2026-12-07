export interface AdminRolloutUpdateRequest {
  rolloutStrategy: 'full' | 'staged' | 'pause';
  targetPercentage: number;
  regionFilter?: string[];
  deviceFilter?: Record<string, unknown>;
  /** Required when pausing a rollout. */
  reasonCode?: string;
  /** Required when pausing a rollout and reasonCode is absent. */
  reasonDetail?: string;
}
