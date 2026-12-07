import type { Rollout } from './rollout';

export interface RolloutResponse {
  code: 0;
  data: unknown & { item: Rollout; };
  /** Server-owned request correlation id. */
  traceId: string;
}
