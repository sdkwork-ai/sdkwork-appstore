import type { AppDownloadProfile } from './app-download-profile';

export interface AppDownloadProfileResponse {
  code: 0;
  data: unknown & { item: AppDownloadProfile; };
  /** Server-owned request correlation id. */
  traceId: string;
}
