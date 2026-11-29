import type { PageInfo } from './page-info';
import type { ReleaseArtifact } from './release-artifact';

export interface ReleaseArtifactPageResponse {
  code: 0;
  data: unknown & { items: ReleaseArtifact[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
