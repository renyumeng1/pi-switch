import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

interface StatePanelProps {
  icon: LucideIcon;
  title: string;
  action?: ReactNode;
  tone?: 'neutral' | 'warning' | 'danger';
}

export function StatePanel({ icon: Icon, title, action, tone = 'neutral' }: StatePanelProps) {
  return (
    <div
      className={`state-panel state-panel-${tone}`}
      role={tone === 'danger' ? 'alert' : 'status'}
    >
      <Icon aria-hidden="true" size={20} strokeWidth={1.8} />
      <span>{title}</span>
      {action ? <div className="state-panel-action">{action}</div> : null}
    </div>
  );
}
