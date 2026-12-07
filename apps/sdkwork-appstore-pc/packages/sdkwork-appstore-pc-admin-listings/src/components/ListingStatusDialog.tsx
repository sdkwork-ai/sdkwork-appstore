import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import {
  APPSTORE_ADMIN_LIFECYCLE_STATES,
  APPSTORE_ADMIN_LISTING_OPERATIONS,
  toAdminLifecycleState,
  type AppstoreAdminListingSummary,
  useAppstoreAdminServices,
} from '@sdkwork/appstore-pc-admin-core';
import {
  AdminActionButton,
  AdminCommandError,
  AdminDialog,
  AdminFormField,
  ADMIN_INPUT_CLASS,
  useAdminCommand,
} from '@sdkwork/appstore-pc-admin-shell';

export interface ListingStatusDialogProps {
  open: boolean;
  listing: AppstoreAdminListingSummary;
  onClose: () => void;
}

/**
 * Operator lifecycle transition for one listing.
 *
 * Publication stays a moderation decision: an operator can suspend or delist a
 * live listing and reinstate it, but cannot publish a draft. The dialog requires a
 * reason for any removal because the backend records it in the operator audit
 * ledger.
 */
export function ListingStatusDialog({ listing, onClose, open }: ListingStatusDialogProps) {
  const { t } = useTranslation();
  const services = useAppstoreAdminServices();
  const command = useAdminCommand(APPSTORE_ADMIN_LISTING_OPERATIONS.updateStatus);
  const [target, setTarget] = useState(
    listing.listingStatus.toLowerCase() === 'active' ? 'delisted' : 'active',
  );
  const [reasonCode, setReasonCode] = useState('');
  const [reasonDetail, setReasonDetail] = useState('');
  const [validationError, setValidationError] = useState('');

  const submit = async () => {
    const listingStatus = toAdminLifecycleState(target);
    if (!listingStatus) {
      return;
    }
    if (listingStatus !== 'active' && !reasonCode.trim() && !reasonDetail.trim()) {
      setValidationError(t('adminListings.statusDialog.reasonRequired'));
      return;
    }
    setValidationError('');
    const succeeded = await command.run(() =>
      services.listings.updateStatus(listing.listingId, {
        listingStatus,
        ...(reasonCode.trim() ? { reasonCode: reasonCode.trim() } : {}),
        ...(reasonDetail.trim() ? { reasonDetail: reasonDetail.trim() } : {}),
      }),
    );
    if (succeeded) {
      onClose();
    }
  };

  return (
    <AdminDialog
      description={t('adminListings.statusDialog.description')}
      open={open}
      size="lg"
      title={t('adminListings.statusDialog.title')}
      onClose={onClose}
      footer={
        <>
          <AdminActionButton onClick={onClose} disabled={command.submitting}>
            {t('adminShell.common.cancel')}
          </AdminActionButton>
          <AdminActionButton onClick={submit} variant="danger" disabled={command.submitting}>
            {command.submitting
              ? t('adminListings.statusDialog.submitting')
              : t('adminListings.statusDialog.submit')}
          </AdminActionButton>
        </>
      }
    >
      <div className="space-y-3">
        <AdminFormField htmlFor="listing-status-target" label={t('adminListings.statusDialog.target')}>
          <select
            id="listing-status-target"
            className={ADMIN_INPUT_CLASS}
            value={target}
            onChange={(event) => setTarget(event.target.value)}
          >
            {APPSTORE_ADMIN_LIFECYCLE_STATES.map((option) => (
              <option key={option} value={option}>
                {t(`adminListings.statusDialog.status.${option}`)}
              </option>
            ))}
          </select>
        </AdminFormField>
        <AdminFormField htmlFor="listing-status-reason-code" label={t('adminListings.statusDialog.reasonCode')}>
          <input
            id="listing-status-reason-code"
            className={ADMIN_INPUT_CLASS}
            placeholder={t('adminListings.statusDialog.reasonCodePlaceholder')}
            value={reasonCode}
            onChange={(event) => setReasonCode(event.target.value)}
          />
        </AdminFormField>
        <AdminFormField
          htmlFor="listing-status-reason-detail"
          label={t('adminListings.statusDialog.reasonDetail')}
        >
          <textarea
            id="listing-status-reason-detail"
            className={ADMIN_INPUT_CLASS}
            rows={3}
            placeholder={t('adminListings.statusDialog.reasonDetailPlaceholder')}
            value={reasonDetail}
            onChange={(event) => setReasonDetail(event.target.value)}
          />
        </AdminFormField>
        {validationError ? <p className="text-sm text-store-danger">{validationError}</p> : null}
        <AdminCommandError error={command.error} />
      </div>
    </AdminDialog>
  );
}
