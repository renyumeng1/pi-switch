import type { BootstrapTransport } from './transport';
import { TauriBootstrapTransport } from './transport';

export function usesPreviewTransport(development: boolean, tauriAvailable: boolean): boolean {
  return development && !tauriAvailable;
}

export async function createBootstrapTransport(): Promise<BootstrapTransport> {
  if (usesPreviewTransport(import.meta.env.DEV, Boolean(window.__TAURI_INTERNALS__))) {
    const { PreviewBootstrapTransport } = await import('./previewTransport');
    return new PreviewBootstrapTransport(window.location.search);
  }

  return new TauriBootstrapTransport();
}
