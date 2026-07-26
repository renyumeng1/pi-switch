import {
  Bot,
  ChartNoAxesCombined,
  Cloud,
  FileText,
  Gauge,
  LayoutDashboard,
  MessagesSquare,
  Network,
  Package,
  PlugZap,
  Settings,
  Sparkles,
  type LucideIcon,
} from 'lucide-react';

import type { TranslationKey } from '../lib/i18n/translations';

export type NavigationPath =
  | '/'
  | '/models'
  | '/packages'
  | '/prompts'
  | '/skills'
  | '/mcp'
  | '/gateway'
  | '/usage'
  | '/sessions'
  | '/sync'
  | '/settings';

export interface NavigationItem {
  path: NavigationPath;
  labelKey: TranslationKey;
  icon: LucideIcon;
  exact?: boolean;
}

export interface NavigationGroup {
  labelKey?: TranslationKey;
  items: readonly NavigationItem[];
}

export const navigationGroups: readonly NavigationGroup[] = [
  {
    items: [{ path: '/', labelKey: 'nav.overview', icon: LayoutDashboard, exact: true }],
  },
  {
    labelKey: 'nav.group.configure',
    items: [
      { path: '/models', labelKey: 'nav.models', icon: Bot },
      { path: '/packages', labelKey: 'nav.packages', icon: Package },
      { path: '/prompts', labelKey: 'nav.prompts', icon: FileText },
      { path: '/skills', labelKey: 'nav.skills', icon: Sparkles },
      { path: '/mcp', labelKey: 'nav.mcp', icon: PlugZap },
    ],
  },
  {
    labelKey: 'nav.group.operate',
    items: [
      { path: '/gateway', labelKey: 'nav.gateway', icon: Network },
      { path: '/usage', labelKey: 'nav.usage', icon: ChartNoAxesCombined },
      { path: '/sessions', labelKey: 'nav.sessions', icon: MessagesSquare },
    ],
  },
  {
    labelKey: 'nav.group.system',
    items: [
      { path: '/sync', labelKey: 'nav.sync', icon: Cloud },
      { path: '/settings', labelKey: 'nav.settings', icon: Settings },
    ],
  },
] as const;

export const pageIcons: Record<Exclude<NavigationPath, '/'>, LucideIcon> = {
  '/models': Bot,
  '/packages': Package,
  '/prompts': FileText,
  '/skills': Sparkles,
  '/mcp': PlugZap,
  '/gateway': Network,
  '/usage': Gauge,
  '/sessions': MessagesSquare,
  '/sync': Cloud,
  '/settings': Settings,
};
