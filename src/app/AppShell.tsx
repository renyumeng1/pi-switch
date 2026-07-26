import { Link, Outlet } from '@tanstack/react-router';
import { AlertTriangle, ChevronRight } from 'lucide-react';

import { useBootstrapQuery } from '../lib/bootstrap/useBootstrapQuery';
import { useLocale } from '../lib/i18n/LocaleContext';
import { PiContextHeader } from './PiContextHeader';
import { SidebarNavigation } from './SidebarNavigation';

export function AppShell() {
  const { t } = useLocale();
  const bootstrap = useBootstrapQuery();

  return (
    <div className="app-frame">
      <a className="skip-link" href="#main-content">
        {t('app.skipToContent')}
      </a>
      <SidebarNavigation />
      <div className="app-workspace">
        <PiContextHeader />
        {bootstrap.data?.recoveryRequired ? (
          <div className="recovery-banner" role="alert">
            <AlertTriangle aria-hidden="true" size={18} />
            <span>{t('overview.recoveryTitle')}</span>
            <Link to="/settings" className="recovery-link">
              {t('overview.recoveryAction')}
              <ChevronRight aria-hidden="true" size={16} />
            </Link>
          </div>
        ) : null}
        <main id="main-content" className="page-content" tabIndex={-1}>
          <Outlet />
        </main>
      </div>
    </div>
  );
}
