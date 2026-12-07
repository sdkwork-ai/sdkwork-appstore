import { useTranslation } from 'react-i18next';
import {
  APPSTORE_ADMIN_DOWNLOAD_GRANT_OPERATIONS,
  type AppstoreAdminDownloadGrant,
  useAppstoreAdminServices,
} from '@sdkwork/appstore-pc-admin-core';

import { ReleaseTakedownDialog } from './ReleaseTakedownDialog';

export interface DownloadGrantRevokeDialogProps {
  open: boolean;
  grant: AppstoreAdminDownloadGrant;
  onClose: () => void;
}

/**
 * Revocation confirmation for one download grant.
 *
 * Revoking is how an operator stops a leaked installer link, so the dialog is the
 * shared reason-capturing takedown dialog with grant-specific copy. The shared
 * dialog owns the command state and the error surface.
 */
export function DownloadGrantRevokeDialog({ grant, onClose, open }: DownloadGrantRevokeDialogProps) {
  const { t } = useTranslation();
  const services = useAppstoreAdminServices();

  return (
    <ReleaseTakedownDialog
      description={`${t('adminOperations.revokeDialog.description')} (${grant.grantNo || grant.grantId})`}
      open={open}
      operationId={APPSTORE_ADMIN_DOWNLOAD_GRANT_OPERATIONS.revokeGrant}
      submitLabel={t('adminOperations.revokeDialog.submit')}
      title={t('adminOperations.revokeDialog.title')}
      onClose={onClose}
      onSubmit={(reason) => services.downloadGrants.revokeGrant(grant.grantId, reason)}
    />
  );
}
