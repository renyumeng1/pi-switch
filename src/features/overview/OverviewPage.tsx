import { Link } from '@tanstack/react-router';
import {
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  CircleDashed,
  RefreshCw,
  ShieldAlert,
} from 'lucide-react';

import { PageHeader } from '../../components/PageHeader';
import { RefreshButton } from '../../components/RefreshButton';
import { StatusBadge } from '../../components/StatusBadge';
import { useBootstrapQuery } from '../../lib/bootstrap/useBootstrapQuery';
import { useLocale } from '../../lib/i18n/LocaleContext';

export function OverviewPage() {
  const { t } = useLocale();
  const bootstrap = useBootstrapQuery();
  const refresh = () => void bootstrap.refetch();
  const context = bootstrap.data?.piContext;
  const available = context?.detection === 'available';

  const attention = (() => {
    if (bootstrap.isError) {
      return { icon: AlertTriangle, text: t('error.title'), tone: 'danger' as const };
    }
    if (bootstrap.data?.recoveryRequired) {
      return { icon: AlertTriangle, text: t('overview.recoveryTitle'), tone: 'warning' as const };
    }
    switch (context?.detection) {
      case 'missing':
        return { icon: AlertTriangle, text: t('overview.piMissing'), tone: 'warning' as const };
      case 'unsupported':
        return { icon: ShieldAlert, text: t('overview.piUnsupported'), tone: 'warning' as const };
      case 'permissionDenied':
        return {
          icon: ShieldAlert,
          text: t('overview.piPermissionDenied'),
          tone: 'danger' as const,
        };
      case 'checking':
      case undefined:
        return { icon: CircleDashed, text: t('overview.piChecking'), tone: 'info' as const };
      case 'available':
        return { icon: CheckCircle2, text: t('overview.noIssues'), tone: 'healthy' as const };
    }
  })();
  const AttentionIcon = attention.icon;

  return (
    <div className="page-stack overview-page">
      <PageHeader
        title={t('overview.title')}
        actions={
          <RefreshButton
            label={t('common.refresh')}
            pending={bootstrap.isFetching}
            onClick={refresh}
          />
        }
      />

      <section className="current-model-band" aria-labelledby="current-model-title">
        <div>
          <p className="section-eyebrow" id="current-model-title">
            {t('overview.currentModel')}
          </p>
          <strong className="current-model-name">
            {context?.effectiveModelLabel ?? t('overview.modelUnavailable')}
          </strong>
        </div>
        <div className="current-model-meta">
          <StatusBadge tone={available ? 'healthy' : 'neutral'}>
            {available ? t('status.direct') : t('status.unavailable')}
          </StatusBadge>
          {available ? (
            <Link to="/models" className="button button-primary">
              {t('nav.models')}
              <ArrowRight aria-hidden="true" size={16} />
            </Link>
          ) : (
            <RefreshButton
              label={t('common.refresh')}
              pending={bootstrap.isFetching}
              onClick={refresh}
            />
          )}
        </div>
      </section>

      <section className="work-section" aria-labelledby="attention-title">
        <div className="work-section-header">
          <h2 id="attention-title">{t('overview.needsAttention')}</h2>
          <span className="section-count">{attention.tone === 'healthy' ? 0 : 1}</span>
        </div>
        <div className="operation-row">
          <AttentionIcon aria-hidden="true" size={18} className={`tone-${attention.tone}`} />
          <span>{attention.text}</span>
          {attention.tone === 'healthy' ? null : (
            <button
              type="button"
              className="text-button"
              onClick={refresh}
              disabled={bootstrap.isFetching}
            >
              <RefreshCw
                aria-hidden="true"
                size={15}
                className={bootstrap.isFetching ? 'spin' : ''}
              />
              {t('common.retry')}
            </button>
          )}
        </div>
      </section>

      <section className="work-section" aria-labelledby="services-title">
        <div className="work-section-header">
          <h2 id="services-title">{t('overview.services')}</h2>
        </div>
        <div className="status-table" role="table" aria-label={t('overview.services')}>
          <div className="status-table-row" role="row">
            <span role="cell">{t('overview.packageUpdates')}</span>
            <StatusBadge>{t('status.unavailable')}</StatusBadge>
          </div>
          <div className="status-table-row" role="row">
            <span role="cell">{t('overview.gateway')}</span>
            <StatusBadge>{t('status.notRunning')}</StatusBadge>
          </div>
          <div className="status-table-row" role="row">
            <span role="cell">{t('overview.sync')}</span>
            <StatusBadge>{t('status.notConfigured')}</StatusBadge>
          </div>
        </div>
      </section>

      <section className="work-section" aria-labelledby="operations-title">
        <div className="work-section-header">
          <h2 id="operations-title">{t('overview.recentOperations')}</h2>
        </div>
        <div className="empty-row">
          <CircleDashed aria-hidden="true" size={17} />
          <span>{t('overview.noOperations')}</span>
        </div>
      </section>
    </div>
  );
}
