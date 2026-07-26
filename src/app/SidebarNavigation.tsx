import * as Tooltip from '@radix-ui/react-tooltip';
import { Link } from '@tanstack/react-router';
import { PanelLeftClose, PanelLeftOpen } from 'lucide-react';
import { useEffect, useState } from 'react';

import appIcon from '../../src-tauri/icons/64x64.png';
import { IconButton } from '../components/IconButton';
import { useLocale } from '../lib/i18n/LocaleContext';
import { navigationGroups } from './navigation';

const STORAGE_KEY = 'pi-switch.navigation-collapsed';
const COMPACT_QUERY = '(max-width: 1050px)';

function initialCollapsed(): boolean {
  return window.localStorage.getItem(STORAGE_KEY) === 'true';
}

function initialCompact(): boolean {
  return window.matchMedia(COMPACT_QUERY).matches;
}

export function SidebarNavigation() {
  const { t } = useLocale();
  const [collapsed, setCollapsed] = useState(initialCollapsed);
  const [compact, setCompact] = useState(initialCompact);

  useEffect(() => {
    const media = window.matchMedia(COMPACT_QUERY);
    const update = () => setCompact(media.matches);
    media.addEventListener('change', update);
    return () => media.removeEventListener('change', update);
  }, []);

  useEffect(() => {
    window.localStorage.setItem(STORAGE_KEY, String(collapsed));
  }, [collapsed]);

  const effectiveCollapsed = collapsed || compact;
  const toggleLabel = effectiveCollapsed ? t('nav.expand') : t('nav.collapse');

  return (
    <aside
      className="sidebar"
      data-collapsed={effectiveCollapsed || undefined}
      data-compact={compact || undefined}
    >
      <div className="sidebar-brand">
        <img src={appIcon} width="30" height="30" alt="" />
        <span className="sidebar-brand-label">{t('app.name')}</span>
        <IconButton
          className="sidebar-toggle"
          icon={collapsed ? PanelLeftOpen : PanelLeftClose}
          label={toggleLabel}
          size="small"
          aria-expanded={!effectiveCollapsed}
          onClick={() => setCollapsed((value) => !value)}
        />
      </div>

      <nav className="sidebar-nav" aria-label={t('nav.label')}>
        {navigationGroups.map((group, groupIndex) => (
          <div className="nav-group" key={group.labelKey ?? `primary-${groupIndex}`}>
            {group.labelKey ? <p className="nav-group-label">{t(group.labelKey)}</p> : null}
            {group.items.map(({ path, labelKey, icon: Icon, exact }) => {
              const label = t(labelKey);
              const link = (
                <Link
                  key={path}
                  to={path}
                  activeOptions={exact ? { exact: true } : {}}
                  className="nav-link"
                  activeProps={{ className: 'nav-link nav-link-active' }}
                  aria-label={label}
                >
                  <Icon aria-hidden="true" size={18} strokeWidth={1.8} />
                  <span className="nav-link-label">{label}</span>
                </Link>
              );

              if (!effectiveCollapsed) {
                return link;
              }

              return (
                <Tooltip.Root key={path}>
                  <Tooltip.Trigger asChild>{link}</Tooltip.Trigger>
                  <Tooltip.Portal>
                    <Tooltip.Content
                      className="tooltip-content nav-tooltip"
                      side="right"
                      sideOffset={8}
                    >
                      {label}
                      <Tooltip.Arrow className="tooltip-arrow" />
                    </Tooltip.Content>
                  </Tooltip.Portal>
                </Tooltip.Root>
              );
            })}
          </div>
        ))}
      </nav>
    </aside>
  );
}
