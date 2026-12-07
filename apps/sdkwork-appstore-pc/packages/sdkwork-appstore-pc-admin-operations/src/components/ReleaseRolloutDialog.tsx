import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import {
  APPSTORE_ADMIN_ROLLOUT_STRATEGIES,
  type AppstoreAdminRolloutInput,
  type AppstoreAdminRolloutStrategy,
} from '@sdkwork/appstore-pc-admin-core';
import {
  AdminActionButton,
  AdminCommandError,
  AdminDialog,
  AdminFormField,
  ADMIN_INPUT_CLASS,
  useAdminCommand,
} from '@sdkwork/appstore-pc-admin-shell';

export interface ReleaseRolloutDialogProps {
  open: boolean;
  releaseId: string;
  currentPercentage: number;
  onClose: () => void;
  onSubmit: (input: AppstoreAdminRolloutInput) => Promise<unknown>;
}

/**
 * Operator rollout control.
 *
 * Delivery speed is the one lever an operator owns on a published release, so the
 * dialog always shows the percentage explicitly and forces a reason before pausing
 * (the backend records it in the audit ledger).
 */
export function ReleaseRolloutDialog({
  currentPercentage,
  onClose,
  onSubmit,
  open,
  releaseId,
}: ReleaseRolloutDialogProps) {
  const { t } = useTranslation();
  const command = useAdminCommand('appstore.releases.admin.rollout.update');
  const [strategy, setStrategy] = useState<AppstoreAdminRolloutStrategy>('staged');
  const [percentage, setPercentage] = useState(String(currentPercentage));
  const [reasonCode, setReasonCode] = useState('');
  const [reasonDetail, setReasonDetail] = useState('');
  const [validationError, setValidationError] = useState('');

  const submit = async () => {
    const target = Number(percentage);
    if (strategy === 'pause' && !reasonCode.trim() && !reasonDetail.trim()) {
      setValidationError(t('adminOperations.rolloutDialog.pauseReasonRequired'));
      return;
    }
    setValidationError('');
    const succeeded = await command.run(() =>
      onSubmit({
        rolloutStrategy: strategy,
        targetPercentage: strategy === 'pause' ? Number.isFinite(target) ? target : 0 : target,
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
      description={t('adminOperations.rolloutDialog.description')}
      open={open}
      size="lg"
      title={t('adminOperations.rolloutDialog.title')}
      onClose={onClose}
      footer={
        <>
          <AdminActionButton onClick={onClose} disabled={command.submitting}>
            {t('adminShell.common.cancel')}
          </AdminActionButton>
          <AdminActionButton
            onClick={submit}
            variant="primary"
            disabled={command.submitting}
            title={releaseId}
          >
            {command.submitting
              ? t('adminOperations.rolloutDialog.submitting')
              : t('adminOperations.rolloutDialog.submit')}
          </AdminActionButton>
        </>
      }
    >
      <div className="space-y-3">
        <AdminFormField htmlFor="rollout-strategy" label={t('adminOperations.rolloutDialog.strategy')}>
          <select
            id="rollout-strategy"
            className={ADMIN_INPUT_CLASS}
            value={strategy}
            onChange={(event) => setStrategy(event.target.value as AppstoreAdminRolloutStrategy)}
          >
            {APPSTORE_ADMIN_ROLLOUT_STRATEGIES.map((option) => (
              <option key={option} value={option}>
                {t(
                  option === 'full'
                    ? 'adminOperations.rolloutDialog.strategyFull'
                    : option === 'staged'
                      ? 'adminOperations.rolloutDialog.strategyStaged'
                      : 'adminOperations.rolloutDialog.strategyPause',
                )}
              </option>
            ))}
          </select>
        </AdminFormField>
        <AdminFormField
          htmlFor="rollout-percentage"
          label={t('adminOperations.rolloutDialog.targetPercentage')}
        >
          <input
            id="rollout-percentage"
            className={ADMIN_INPUT_CLASS}
            inputMode="numeric"
            max={100}
            min={0}
            type="number"
            value={percentage}
            onChange={(event) => setPercentage(event.target.value)}
          />
        </AdminFormField>
        <AdminFormField htmlFor="rollout-reason-code" label={t('adminOperations.rolloutDialog.reasonCode')}>
          <input
            id="rollout-reason-code"
            className={ADMIN_INPUT_CLASS}
            placeholder={t('adminOperations.rolloutDialog.reasonCodePlaceholder')}
            value={reasonCode}
            onChange={(event) => setReasonCode(event.target.value)}
          />
        </AdminFormField>
        <AdminFormField htmlFor="rollout-reason-detail" label={t('adminOperations.rolloutDialog.reasonDetail')}>
          <textarea
            id="rollout-reason-detail"
            className={ADMIN_INPUT_CLASS}
            rows={2}
            placeholder={t('adminOperations.rolloutDialog.reasonDetailPlaceholder')}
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
