import { Network } from 'lucide-react';

import { ResourceStatePage } from '../shared/ResourceStatePage';

export function GatewayPage() {
  return <ResourceStatePage titleKey="page.gateway" icon={Network} />;
}
