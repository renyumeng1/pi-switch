import { AlertTriangle, CheckCircle2 } from 'lucide-react';

import { PageHeader } from '../../components/PageHeader';
import { StatusBadge } from '../../components/StatusBadge';
import { useBootstrapQuery } from '../../lib/bootstrap/useBootstrapQuery';
import { useLocale } from '../../lib/i18n/LocaleContext';
import { useTheme } from '../../lib/theme/ThemeContext';

export function SettingsPage() {
  const { locale, setLocale, t } = useLocale();
  const { mode, setMode } = useTheme();
  const bootstrap = useBootstrapQuery();

  return (
    <div className="page-stack settings-page">
      <PageHeader title={t('page.settings')} />
      <section className="settings-section" aria-labelledby="appearance-title">
        <h2 id="appearance-title">{t('settings.appearance')}</h2>
        <div className="settings-row">
          <label htmlFor="settings-theme">{t('theme.label')}</label>
          <select
            id="settings-theme"
            className="form-select"
            value={mode}
            onChange={(event) => {
              const value = event.target.value;
              setMode(value === 'light' || value === 'dark' ? value : 'system');
            }}
          >
            <option value="system">{t('theme.system')}</option>
            <option value="light">{t('theme.light')}</option>
            <option value="dark">{t('theme.dark')}</option>
          </select>
        </div>
        <div className="settings-row">
          <label htmlFor="settings-locale">{t('locale.label')}</label>
          <select
            id="settings-locale"
            className="form-select"
            value={locale}
            onChange={(event) => setLocale(event.target.value === 'en-US' ? 'en-US' : 'zh-CN')}
          >
            <option value="zh-CN">简体中文</option>
            <option value="en-US">English</option>
          </select>
        </div>
      </section>

      <section className="settings-section" aria-labelledby="application-title">
        <h2 id="application-title">{t('settings.application')}</h2>
        <div className="settings-row">
          <span>{t('settings.version')}</span>
          <code>{bootstrap.data?.appVersion ?? '0.1.0'}</code>
        </div>
        <div className="settings-row">
          <span>{t('header.pi')}</span>
          <StatusBadge
            tone={bootstrap.data?.piContext.detection === 'available' ? 'healthy' : 'warning'}
          >
            {bootstrap.data?.piContext.detection === 'available'
              ? t('status.available')
              : t('status.unavailable')}
          </StatusBadge>
        </div>
      </section>

      <section className="settings-section" aria-labelledby="recovery-title">
        <h2 id="recovery-title">{t('settings.recovery')}</h2>
        <div className="settings-row recovery-settings-row">
          {bootstrap.data?.recoveryRequired ? (
            <AlertTriangle aria-hidden="true" className="tone-warning" size={18} />
          ) : (
            <CheckCircle2 aria-hidden="true" className="tone-healthy" size={18} />
          )}
          <span>
            {bootstrap.data?.recoveryRequired
              ? t('settings.recoveryPending')
              : t('settings.recoveryClear')}
          </span>
        </div>
      </section>
    </div>
  );
}
