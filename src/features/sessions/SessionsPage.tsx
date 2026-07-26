import { MessagesSquare } from 'lucide-react';

import { ResourceStatePage } from '../shared/ResourceStatePage';

export function SessionsPage() {
  return <ResourceStatePage titleKey="page.sessions" icon={MessagesSquare} />;
}
