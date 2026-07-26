import {
  CircleX,
  Inbox,
  LoaderCircle,
  LockKeyhole,
  SearchX,
  ShieldAlert,
  type LucideIcon,
} from 'lucide-react';

import { PageHeader } from '../../components/PageHeader';
import { RefreshButton } from '../../components/RefreshButton';
import { StatePanel } from '../../components/StatePanel';
import { useBootstrapQuery } from '../../lib/bootstrap/useBootstrapQuery';
import { useLocale } from '../../lib/i18n/LocaleContext';
import type { TranslationKey } from '../../lib/i18n/translations';

interface ResourceStatePageProps {
  titleKey: TranslationKey;
  icon: LucideIcon;
}

export function ResourceStatePage({ titleKey, icon: PageIcon }: ResourceStatePageProps) {
  const { t } = useLocale();
  const bootstrap = useBootstrapQuery();
  const refresh = () => void bootstrap.refetch();

  let state: {
    icon: LucideIcon;
    title: string;
    tone: 'neutral' | 'warning' | 'danger';
  };

  if (bootstrap.isPending) {
    state = { icon: LoaderCircle, title: t('page.stateChecking'), tone: 'neutral' };
  } else if (bootstrap.isError) {
    state = { icon: CircleX, title: t('error.title'), tone: 'danger' };
  } else {
    switch (bootstrap.data.piContext.detection) {
      case 'checking':
        state = { icon: LoaderCircle, title: t('page.stateChecking'), tone: 'neutral' };
        break;
      case 'available':
        state = { icon: Inbox, title: t('page.stateUnavailable'), tone: 'neutral' };
        break;
      case 'missing':
        state = { icon: SearchX, title: t('overview.piMissing'), tone: 'warning' };
        break;
      case 'unsupported':
        state = { icon: ShieldAlert, title: t('page.stateReadOnly'), tone: 'warning' };
        break;
      case 'permissionDenied':
        state = { icon: LockKeyhole, title: t('page.statePermission'), tone: 'danger' };
        break;
    }
  }

  return (
    <div className="page-stack">
      <PageHeader
        title={t(titleKey)}
        actions={
          <RefreshButton
            label={t('common.refresh')}
            pending={bootstrap.isFetching}
            onClick={refresh}
          />
        }
      />
      <section
        className="work-section resource-state-section"
        aria-labelledby="resource-state-title"
      >
        <div className="work-section-title-row">
          <PageIcon aria-hidden="true" size={18} strokeWidth={1.8} />
          <h2 id="resource-state-title">{t(titleKey)}</h2>
        </div>
        <StatePanel
          icon={state.icon}
          title={state.title}
          tone={state.tone}
          action={
            bootstrap.isError || bootstrap.data?.piContext.detection === 'missing' ? (
              <RefreshButton
                label={t('common.retry')}
                pending={bootstrap.isFetching}
                onClick={refresh}
              />
            ) : undefined
          }
        />
      </section>
    </div>
  );
}
