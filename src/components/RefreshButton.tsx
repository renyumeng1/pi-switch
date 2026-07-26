import { RefreshCw } from 'lucide-react';

interface RefreshButtonProps {
  label: string;
  pending?: boolean;
  onClick: () => void;
}

export function RefreshButton({ label, pending = false, onClick }: RefreshButtonProps) {
  return (
    <button type="button" className="button button-secondary" onClick={onClick} disabled={pending}>
      <RefreshCw className={pending ? 'spin' : ''} aria-hidden="true" size={16} />
      <span>{label}</span>
    </button>
  );
}
