import { AdminStatusBadge, type AdminStatusTone } from '@sdkwork/appstore-pc-admin-shell';
import { useTranslation } from 'react-i18next';

const RELEASE_STATUS_TONES: Record<string, AdminStatusTone> = {
  draft: 'neutral',
  submitted: 'warning',
  approved: 'info',
  published: 'positive',
  retired: 'critical',
  unknown: 'neutral',
};

export interface ReleaseStatusBadgeProps {
  status: string;
}

/**
 * Release lifecycle badge.
 *
 * The lifecycle is a closed set, so an unrecognized value degrades to the
 * `unknown` label instead of rendering a raw server token.
 */
export function ReleaseStatusBadge({ status }: ReleaseStatusBadgeProps) {
  const { t } = useTranslation();
  const normalized = status.toLowerCase();
  const label = t(`adminOperations.releases.status.${normalized}`, {
    defaultValue: t('adminOperations.releases.status.unknown'),
  });
  return <AdminStatusBadge label={label} tone={RELEASE_STATUS_TONES[normalized] ?? 'neutral'} />;
}
