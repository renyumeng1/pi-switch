import { Activity, Monitor, Moon, Sun, X } from 'lucide-react';
import { useState } from 'react';

import type { PiDetection } from '../bindings/generated';
import { IconButton } from '../components/IconButton';
import { StatusBadge, type StatusTone } from '../components/StatusBadge';
import { useBootstrapQuery } from '../lib/bootstrap/useBootstrapQuery';
import { useLocale } from '../lib/i18n/LocaleContext';
import { useTheme } from '../lib/theme/ThemeContext';
import type { TranslationKey } from '../lib/i18n/translations';

function detectionPresentation(detection: PiDetection): { key: TranslationKey; tone: StatusTone } {
  switch (detection) {
    case 'checking':
      return { key: 'status.checking', tone: 'info' };
    case 'available':
      return { key: 'status.available', tone: 'healthy' };
    case 'missing':
      return { key: 'status.missing', tone: 'warning' };
    case 'unsupported':
      return { key: 'status.unsupported', tone: 'warning' };
    case 'permissionDenied':
      return { key: 'status.permissionDenied', tone: 'danger' };
  }
}

export function PiContextHeader() {
  const { locale, setLocale, t } = useLocale();
  const { mode, cycleMode } = useTheme();
  const bootstrap = useBootstrapQuery();
  const [activityOpen, setActivityOpen] = useState(false);
  const ThemeIcon = mode === 'system' ? Monitor : mode === 'light' ? Sun : Moon;
  const themeLabel = t(`theme.${mode}`);

  const context = bootstrap.data?.piContext;
  const detection = context?.detection ?? 'checking';
  const presentation = detectionPresentation(detection);
  const projectLabel = context?.projectLabel ?? t('overview.projectGlobal');
  const modelLabel = context?.effectiveModelLabel ?? t('overview.modelUnavailable');
  const diagnosticsCount = bootstrap.data?.diagnosticsCount ?? 0;

  return (
    <header className="context-header">
      <div className="context-item context-pi">
        <span className="context-label">{t('header.pi')}</span>
        <StatusBadge tone={presentation.tone}>
          {context?.version ? `${context.version} · ` : ''}
          {t(presentation.key)}
        </StatusBadge>
      </div>
      <div
        className="context-item context-project"
        title={context?.projectPathLabel ?? projectLabel}
      >
        <span className="context-label">{t('header.project')}</span>
        <span className="context-value truncate">{projectLabel}</span>
      </div>
      <div className="context-item context-model" title={modelLabel}>
        <span className="context-label">{t('header.model')}</span>
        <span className="context-value truncate">{modelLabel}</span>
      </div>
      <div className="context-tools">
        <label className="visually-hidden" htmlFor="locale-select">
          {t('locale.label')}
        </label>
        <select
          id="locale-select"
          className="compact-select locale-select"
          value={locale}
          onChange={(event) => setLocale(event.target.value === 'en-US' ? 'en-US' : 'zh-CN')}
        >
          <option value="zh-CN">简体中文</option>
          <option value="en-US">English</option>
        </select>
        <IconButton
          icon={ThemeIcon}
          label={`${t('theme.label')}：${themeLabel}`}
          onClick={cycleMode}
        />
        <div className="activity-anchor">
          <IconButton
            icon={Activity}
            label={t('header.activity')}
            aria-expanded={activityOpen}
            onClick={() => setActivityOpen((value) => !value)}
          />
          {diagnosticsCount > 0 ? <span className="activity-count">{diagnosticsCount}</span> : null}
          {activityOpen ? (
            <section className="activity-panel" aria-label={t('header.activity')}>
              <div className="activity-panel-header">
                <h2>{t('header.activity')}</h2>
                <IconButton
                  icon={X}
                  label={t('common.close')}
                  size="small"
                  onClick={() => setActivityOpen(false)}
                />
              </div>
              <div className="activity-panel-row">
                <StatusBadge tone={diagnosticsCount > 0 ? 'warning' : 'healthy'}>
                  {diagnosticsCount > 0 ? t('overview.needsAttention') : t('overview.noIssues')}
                </StatusBadge>
                <span>{diagnosticsCount}</span>
              </div>
            </section>
          ) : null}
        </div>
      </div>
    </header>
  );
}
