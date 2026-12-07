export interface Rollout {
  releaseId: string;
  rolloutStrategy: string;
  rolloutStatus: string;
  targetPercentage: number;
  currentPercentage: number;
  regionFilter: string[];
  deviceFilter: Record<string, unknown>;
  startedAt?: string;
  completedAt?: string;
  pausedAt?: string;
  createdAt: string;
  updatedAt: string;
}
