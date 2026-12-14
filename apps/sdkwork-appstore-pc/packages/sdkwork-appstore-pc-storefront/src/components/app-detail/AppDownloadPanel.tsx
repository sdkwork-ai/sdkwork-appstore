import { useMemo, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Check, Copy, ExternalLink, Globe2, Monitor, QrCode, Smartphone, type LucideIcon } from 'lucide-react'
import { QrCodeImage } from '@sdkwork/appstore-pc-commons'
import {
  appDetailUrl,
  openDistributionUrl,
  resolveDownloadSurfaces,
  type AppItem,
  type DownloadSurface,
  type DownloadSurfaceKind,
} from '@sdkwork/appstore-pc-core'
import { AppDownloads } from './AppDownloads'

const SURFACE_ICON: Record<DownloadSurfaceKind, LucideIcon> = {
  pc: Monitor,
  h5: Globe2,
  mobileApp: Smartphone,
  miniprogram: QrCode,
}

/** i18n key suffix of each surface under `appDetail.downloadPanel`. */
const SURFACE_KEY: Record<DownloadSurfaceKind, string> = {
  pc: 'pc',
  h5: 'h5',
  mobileApp: 'mobileApp',
  miniprogram: 'miniprogram',
}

interface AppDownloadPanelProps {
  app: AppItem
}

/**
 * Download detail panel of one listing.
 *
 * One place answers "which surface do I take this application on, and where":
 * the PC build matrix, the H5 build, the mobile-app code, and the mini-program
 * code. Only surfaces the listing resolves are offered. The code targets come
 * from the operator download profile (CloudRouter App Center) with the seeded
 * per-platform link as fallback, so a store operator can re-point a code
 * without a storefront release.
 *
 * The canonical detail URL is produced by `appDetailUrl`, the same contract
 * every copy action and QR fallback uses.
 */
export function AppDownloadPanel({ app }: AppDownloadPanelProps) {
  const { t } = useTranslation()
  const surfaces = useMemo(() => resolveDownloadSurfaces(app), [app])
  const [requestedKind, setRequestedKind] = useState<DownloadSurfaceKind | undefined>(surfaces[0]?.kind)
  const [copiedTarget, setCopiedTarget] = useState<string | undefined>(undefined)
  const [copyFailed, setCopyFailed] = useState(false)

  if (surfaces.length === 0) {
    return null
  }

  const active = surfaces.find((surface) => surface.kind === requestedKind) ?? surfaces[0]
  const origin = typeof window === 'undefined' ? undefined : window.location.origin
  const shareUrl = appDetailUrl(app.id, origin)
  const targetOf = (surface: DownloadSurface): string =>
    surface.url ?? appDetailUrl(app.id, origin)
  const surfaceTitle = (surface: DownloadSurface): string => {
    if (surface.kind === 'miniprogram' && surface.platformCode) {
      return t(`appDetail.downloadPanel.miniprogram.platformNames.${surface.platformCode}`, {
        defaultValue: t('appDetail.downloadPanel.miniprogram.title'),
      })
    }
    return t(`appDetail.downloadPanel.${SURFACE_KEY[surface.kind]}.title`)
  }
  const surfaceDescription = (surface: DownloadSurface): string =>
    t(`appDetail.downloadPanel.${SURFACE_KEY[surface.kind]}.description`)

  const copy = async (value: string, key: string) => {
    if (!value) {
      return
    }
    try {
      await navigator.clipboard.writeText(value)
      setCopyFailed(false)
      setCopiedTarget(key)
      window.setTimeout(() => setCopiedTarget((current) => (current === key ? undefined : current)), 1600)
    } catch {
      setCopiedTarget(undefined)
      setCopyFailed(true)
    }
  }

  const ActiveIcon = SURFACE_ICON[active.kind]

  return (
    <div className="mt-10 border-t border-store-line-soft pt-8" data-app-download-panel>
      <div className="mb-4 flex flex-wrap items-baseline justify-between gap-2">
        <h3 className="text-2xl font-bold text-store-ink">{t('appDetail.downloadPanel.title')}</h3>
        <p className="text-xs text-store-ink-faint">{t('appDetail.downloadPanel.subtitle')}</p>
      </div>

      <div
        role="tablist"
        aria-label={t('appDetail.downloadPanel.title')}
        className="mb-4 inline-flex max-w-full flex-wrap gap-1 rounded-full border border-store-line bg-store-raised p-1"
      >
        {surfaces.map((surface) => {
          const Icon = SURFACE_ICON[surface.kind]
          const selected = surface.kind === active.kind
          return (
            <button
              key={surface.kind}
              type="button"
              role="tab"
              aria-selected={selected}
              aria-controls={`download-surface-${surface.kind}`}
              id={`download-surface-tab-${surface.kind}`}
              onClick={() => setRequestedKind(surface.kind)}
              className={`inline-flex cursor-pointer items-center gap-1.5 rounded-full px-3.5 py-1.5 text-sm font-medium transition-colors ${
                selected
                  ? 'bg-store-card text-store-ink shadow-sm'
                  : 'text-store-ink-faint hover:text-store-ink'
              }`}
            >
              <Icon className="h-4 w-4" />
              {surfaceTitle(surface)}
            </button>
          )
        })}
      </div>

      <section
        aria-labelledby={`download-surface-tab-${active.kind}`}
        id={`download-surface-${active.kind}`}
        role="tabpanel"
        className="rounded-store-card border border-store-line bg-store-raised p-4"
      >
        <div className="mb-3 flex items-start gap-3">
          <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-store-brand/10 text-store-brand">
            <ActiveIcon className="h-5 w-5" />
          </div>
          <div className="min-w-0">
            <h4 className="text-base font-semibold text-store-ink">{surfaceTitle(active)}</h4>
            <p className="text-xs text-store-ink-faint">{surfaceDescription(active)}</p>
          </div>
        </div>

        {active.kind === 'pc' ? (
          <div className="space-y-3">
            <AppDownloads app={app} embedded />
            {active.url ? (
              <SurfaceLink
                actionLabel={t('appDetail.downloadPanel.open')}
                copied={copiedTarget === 'pc'}
                label={t('appDetail.downloadPanel.pc.accessLabel')}
                onCopy={() => void copy(targetOf(active), 'pc')}
                onOpen={() => openDistributionUrl(active.url)}
                url={active.url}
              />
            ) : null}
          </div>
        ) : (
          <div className="grid gap-4 sm:grid-cols-[auto,minmax(0,1fr)] sm:items-center">
            <div className="mx-auto sm:mx-0">
              <QrCodeImage value={targetOf(active)} size={160} />
            </div>
            <SurfaceLink
              actionLabel={t('appDetail.downloadPanel.open')}
              copied={copiedTarget === active.kind}
              label={surfaceTitle(active)}
              onCopy={() => void copy(targetOf(active), active.kind)}
              onOpen={() => openDistributionUrl(targetOf(active))}
              url={targetOf(active)}
            />
          </div>
        )}
      </section>

      <div className="mt-3 flex flex-wrap items-center gap-2 text-xs text-store-ink-faint">
        <span className="truncate font-mono" title={shareUrl}>
          {shareUrl}
        </span>
        <button
          type="button"
          onClick={() => void copy(shareUrl, 'share')}
          className="inline-flex cursor-pointer items-center gap-1 rounded-full border border-store-line px-2.5 py-1 font-medium text-store-brand transition-colors hover:bg-store-subtle"
        >
          {copiedTarget === 'share' ? <Check className="h-3.5 w-3.5" /> : <Copy className="h-3.5 w-3.5" />}
          {copiedTarget === 'share'
            ? t('appDetail.downloadPanel.copied')
            : t('appDetail.downloadPanel.copyShareLink')}
        </button>
        <span role="status" aria-live="polite" className="text-store-danger">
          {copyFailed ? t('appDetail.downloadPanel.copyFailed') : ''}
        </span>
      </div>
    </div>
  )
}

function SurfaceLink({
  actionLabel,
  copied,
  label,
  onCopy,
  onOpen,
  url,
}: {
  actionLabel: string
  copied: boolean
  label: string
  onCopy: () => void
  onOpen: () => void
  url: string
}) {
  const { t } = useTranslation()
  return (
    <div className="min-w-0 rounded-store-card border border-store-line bg-store-card p-3">
      <p className="mb-1 text-[11px] font-medium uppercase tracking-wide text-store-ink-faint">{label}</p>
      <p className="break-all font-mono text-xs text-store-ink">{url}</p>
      <div className="mt-2 flex flex-wrap items-center gap-2">
        <button
          type="button"
          onClick={onOpen}
          className="inline-flex cursor-pointer items-center gap-1 rounded-full bg-store-brand px-3 py-1.5 text-xs font-medium text-store-on-brand transition-colors hover:bg-store-brand-hover"
        >
          <ExternalLink className="h-3.5 w-3.5" />
          {actionLabel}
        </button>
        <button
          type="button"
          onClick={onCopy}
          aria-label={`${t('appDetail.downloadPanel.copyLink')} ${label}`}
          className="inline-flex cursor-pointer items-center gap-1 rounded-full border border-store-line px-3 py-1.5 text-xs font-medium text-store-ink transition-colors hover:bg-store-subtle"
        >
          {copied ? <Check className="h-3.5 w-3.5" /> : <Copy className="h-3.5 w-3.5" />}
          {copied ? t('appDetail.downloadPanel.copied') : t('appDetail.downloadPanel.copyLink')}
        </button>
      </div>
    </div>
  )
}
