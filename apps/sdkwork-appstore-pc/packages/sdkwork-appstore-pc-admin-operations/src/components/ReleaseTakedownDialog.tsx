import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import {
  AdminActionButton,
  AdminCommandError,
  AdminDialog,
  AdminFormField,
  ADMIN_INPUT_CLASS,
  useAdminCommand,
} from '@sdkwork/appstore-pc-admin-shell';

export interface ReleaseTakedownDialogProps {
  open: boolean;
  operationId: string;
  description: string;
  submitLabel: string;
  title: string;
  onClose: () => void;
  onSubmit: (reason: { reasonCode?: string; reasonDetail?: string }) => Promise<unknown>;
}

/**
 * Reason-capturing confirmation dialog shared by every operator takedown.
 *
 * A takedown is recorded in the operator audit ledger, so the dialog refuses to
 * submit an empty reason instead of letting the backend reject it after a round
 * trip (`BACKEND_UI_SPEC.md` §7: destructive commands confirm and explain).
 */
export function ReleaseTakedownDialog({
  description,
  onClose,
  onSubmit,
  open,
  operationId,
  submitLabel,
  title,
}: ReleaseTakedownDialogProps) {
  const { t } = useTranslation();
  const command = useAdminCommand(operationId);
  const [reasonCode, setReasonCode] = useState('');
  const [reasonDetail, setReasonDetail] = useState('');
  const [validationError, setValidationError] = useState('');

  const submit = async () => {
    if (!reasonCode.trim() && !reasonDetail.trim()) {
      setValidationError(t('adminOperations.retireDialog.reasonRequired'));
      return;
    }
    setValidationError('');
    const succeeded = await command.run(() =>
      onSubmit({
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
      description={description}
      open={open}
      size="lg"
      title={title}
      onClose={onClose}
      footer={
        <>
          <AdminActionButton onClick={onClose} disabled={command.submitting}>
            {t('adminShell.common.cancel')}
          </AdminActionButton>
          <AdminActionButton onClick={submit} variant="danger" disabled={command.submitting}>
            {command.submitting ? t('adminOperations.retireDialog.submitting') : submitLabel}
          </AdminActionButton>
        </>
      }
    >
      <div className="space-y-3">
        <AdminFormField htmlFor="takedown-reason-code" label={t('adminOperations.retireDialog.reasonCode')}>
          <input
            id="takedown-reason-code"
            className={ADMIN_INPUT_CLASS}
            placeholder={t('adminOperations.retireDialog.reasonCodePlaceholder')}
            value={reasonCode}
            onChange={(event) => setReasonCode(event.target.value)}
          />
        </AdminFormField>
        <AdminFormField htmlFor="takedown-reason-detail" label={t('adminOperations.retireDialog.reasonDetail')}>
          <textarea
            id="takedown-reason-detail"
            className={ADMIN_INPUT_CLASS}
            rows={3}
            placeholder={t('adminOperations.retireDialog.reasonDetailPlaceholder')}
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
