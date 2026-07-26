import { commands, type AppErrorDto } from '../../bindings/generated';
import { bootstrapFixture, modelInventoryFixture } from '../../test/fixtures';
import { usesPreviewTransport } from './createBootstrapTransport';
import { TauriBootstrapTransport } from './transport';
import type { AppCommandError } from './transport';

describe('TauriBootstrapTransport', () => {
  it('returns data from the generated command binding', async () => {
    const fixture = bootstrapFixture();
    vi.spyOn(commands, 'getAppBootstrap').mockResolvedValue({ status: 'ok', data: fixture });

    await expect(new TauriBootstrapTransport().getBootstrap()).resolves.toEqual(fixture);
  });

  it('converts typed command failures without adding internal details', async () => {
    const failure: AppErrorDto = {
      code: 'bootstrap.unavailable',
      message: 'Application state is unavailable.',
      field: null,
      operationId: null,
      retryable: true,
      diagnosticId: 'diag-safe-1',
    };
    vi.spyOn(commands, 'getAppBootstrap').mockResolvedValue({ status: 'error', error: failure });

    const expected: Partial<AppCommandError> = {
      name: 'AppCommandError',
      code: failure.code,
      message: failure.message,
      retryable: true,
      diagnosticId: failure.diagnosticId,
    };
    await expect(new TauriBootstrapTransport().getBootstrap()).rejects.toMatchObject(expected);
  });

  it('passes a scoped thinking-level update through the generated binding', async () => {
    const inventory = modelInventoryFixture();
    const result = {
      operationId: 'thinking-operation',
      inventory: {
        ...inventory,
        piContext: { ...inventory.piContext, effectiveThinkingLevel: 'max' as const },
      },
    };
    const command = vi
      .spyOn(commands, 'setThinkingLevel')
      .mockResolvedValue({ status: 'ok', data: result });

    await expect(
      new TauriBootstrapTransport().setThinkingLevel({
        level: 'max',
        scope: 'global',
        sourceRevision: 'settings-revision',
      }),
    ).resolves.toEqual(result);
    expect(command).toHaveBeenCalledWith({
      level: 'max',
      scope: 'global',
      sourceRevision: 'settings-revision',
    });
  });

  it('reads a cache-bypassing inventory refresh through the generated binding', async () => {
    const inventory = modelInventoryFixture();
    const command = vi
      .spyOn(commands, 'refreshModelInventory')
      .mockResolvedValue({ status: 'ok', data: inventory });

    await expect(new TauriBootstrapTransport().refreshModelInventory()).resolves.toEqual(inventory);
    expect(command).toHaveBeenCalledWith();
  });

  it('converts a typed thinking-level command failure', async () => {
    const failure: AppErrorDto = {
      code: 'config.external_change',
      message: 'The Pi configuration changed.',
      field: null,
      operationId: null,
      retryable: true,
      diagnosticId: null,
    };
    vi.spyOn(commands, 'setThinkingLevel').mockResolvedValue({ status: 'error', error: failure });

    await expect(
      new TauriBootstrapTransport().setThinkingLevel({
        level: 'high',
        scope: 'project',
        sourceRevision: 'stale-revision',
      }),
    ).rejects.toMatchObject({
      name: 'AppCommandError',
      code: failure.code,
      retryable: true,
    });
  });

  it('never enables preview fixtures in production', () => {
    expect(usesPreviewTransport(false, false)).toBe(false);
    expect(usesPreviewTransport(false, true)).toBe(false);
    expect(usesPreviewTransport(true, true)).toBe(false);
    expect(usesPreviewTransport(true, false)).toBe(true);
  });
});
