import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';

import { AppProviders } from '../../app/AppProviders';
import type {
  SetThinkingLevelInputDto,
  SwitchModelInputDto,
  UpsertModelProfileInputDto,
} from '../../bindings/generated';
import { AppCommandError, type BootstrapTransport } from '../../lib/bootstrap/transport';
import { bootstrapFixture, modelInventoryFixture, resolvedTransport } from '../../test/fixtures';
import { ModelsPage } from './ModelsPage';

function renderModels(transport: BootstrapTransport) {
  window.localStorage.setItem('pi-switch.locale', 'en-US');
  return render(
    <AppProviders transport={transport}>
      <ModelsPage />
    </AppProviders>,
  );
}

function switchableTransport(): BootstrapTransport {
  const data = bootstrapFixture();
  const inventory = modelInventoryFixture(data);
  return {
    ...resolvedTransport(data),
    getModelInventory: () =>
      Promise.resolve({
        ...inventory,
        models: inventory.models.map((model) => ({
          ...model,
          currentGlobal: false,
          currentEffective: false,
        })),
      }),
  };
}

describe('ModelsPage', () => {
  it('renders the typed inventory and sends a scoped revision when switching', async () => {
    const user = userEvent.setup();
    const base = switchableTransport();
    const switchModel = vi.fn((input: SwitchModelInputDto) => base.switchModel(input));
    renderModels({ ...base, switchModel });

    expect(await screen.findByText('Fixture Model')).toBeVisible();
    expect(screen.getByText('fixture-provider')).toBeVisible();
    expect(screen.getByText('Environment')).toBeVisible();

    await user.click(screen.getByRole('button', { name: 'Switch' }));

    await waitFor(() => {
      expect(switchModel).toHaveBeenCalledWith({
        provider: 'fixture-provider',
        modelId: 'fixture-model',
        scope: 'global',
        sourceRevision: 'fixture-global',
      });
    });
    const success = await screen.findByText('Pi confirmed the new model configuration');
    expect(success).toBeVisible();
    expect(success.closest('[role="status"]')).not.toBeNull();
    expect(success.closest('.models-toolbar')).not.toBeNull();
    const currentButton = await screen.findByRole('button', { name: 'Current' });
    expect(currentButton.closest('.data-table-row')).toHaveClass('data-table-row-current');
  });

  it('lists custom-origin models before built-in models and keeps the table above profiles', async () => {
    const data = bootstrapFixture();
    const inventory = modelInventoryFixture(data);
    const custom = inventory.models[0];
    if (!custom) throw new Error('fixture model is required');
    const builtIn = {
      ...custom,
      stableId: 'aaa-provider\u001fbuiltin-model',
      provider: 'aaa-provider',
      modelId: 'builtin-model',
      displayName: 'Builtin Model',
      origin: 'builtIn' as const,
      credentialState: 'external' as const,
      currentGlobal: false,
      currentEffective: false,
    };
    renderModels({
      ...resolvedTransport(data),
      getModelInventory: () => Promise.resolve({ ...inventory, models: [builtIn, custom] }),
    });

    expect(await screen.findByText('Builtin Model')).toBeVisible();
    const rows = screen.getAllByRole('row').map((row) => row.textContent ?? '');
    const customIndex = rows.findIndex((text) => text.includes('Fixture Model'));
    const builtInIndex = rows.findIndex((text) => text.includes('Builtin Model'));
    expect(customIndex).toBeGreaterThan(0);
    expect(customIndex).toBeLessThan(builtInIndex);

    const profilesTitle = screen.getByRole('heading', { name: 'Provider profiles' });
    expect(
      screen.getByRole('table').compareDocumentPosition(profilesTitle) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
  });

  it('shows credential state without receiving or rendering the credential value', async () => {
    const data = bootstrapFixture();
    const inventory = modelInventoryFixture(data);
    const model = inventory.models[0];
    if (!model) throw new Error('fixture model is required');
    const base = resolvedTransport(data);
    renderModels({
      ...base,
      getModelInventory: () =>
        Promise.resolve({
          ...inventory,
          models: [{ ...model, credentialState: 'literalPresent' }],
        }),
    });

    expect(await screen.findByText('Literal present')).toBeVisible();
    expect(document.body).not.toHaveTextContent('model-canary-secret');
  });

  it('shows Ultra for a mapped model and writes Pi max at the selected scope', async () => {
    const user = userEvent.setup();
    const base = resolvedTransport();
    const setThinkingLevel = vi.fn((input: SetThinkingLevelInputDto) =>
      base.setThinkingLevel(input),
    );
    renderModels({ ...base, setThinkingLevel });

    expect(await screen.findByRole('option', { name: 'Ultra' })).toBeInTheDocument();
    const effort = screen.getByRole('combobox', { name: 'Reasoning effort' });
    await user.selectOptions(effort, 'max');

    await waitFor(() => {
      expect(setThinkingLevel).toHaveBeenCalledWith({
        level: 'max',
        scope: 'global',
        sourceRevision: 'fixture-global',
      });
    });
    expect(await screen.findByText('Applied')).toBeVisible();
  });

  it('re-reads the inventory after an external-change switch failure', async () => {
    const user = userEvent.setup();
    const base = switchableTransport();
    const getModelInventory = vi.fn(() => base.getModelInventory());
    renderModels({
      ...base,
      getModelInventory,
      switchModel: () =>
        Promise.reject(
          new AppCommandError({
            code: 'config.external_change',
            message: 'The Pi configuration changed.',
            field: null,
            operationId: null,
            retryable: true,
            diagnosticId: null,
          }),
        ),
    });

    await user.click(await screen.findByRole('button', { name: 'Switch' }));

    expect(
      await screen.findByText('The configuration changed elsewhere. Reload before switching'),
    ).toBeVisible();
    await waitFor(() => {
      expect(getModelInventory.mock.calls.length).toBeGreaterThan(1);
    });
  });

  it('uses stable localized copy when a switch rejects with an unknown error', async () => {
    const user = userEvent.setup();
    const base = switchableTransport();
    renderModels({
      ...base,
      switchModel: () => Promise.reject(new Error('switch-canary-secret')),
    });

    await user.click(await screen.findByRole('button', { name: 'Switch' }));

    expect(
      await screen.findByText('The model switch failed and no configuration change was confirmed'),
    ).toBeVisible();
    expect(document.body).not.toHaveTextContent('switch-canary-secret');
  });

  it('creates a managed Provider profile and removes the write-only credential field', async () => {
    const user = userEvent.setup();
    const base = resolvedTransport();
    const upsertModelProfile = vi.fn((input: UpsertModelProfileInputDto) =>
      base.upsertModelProfile(input),
    );
    renderModels({ ...base, upsertModelProfile });

    await user.click(await screen.findByRole('button', { name: 'Add profile' }));
    await user.type(screen.getByRole('textbox', { name: 'Provider ID' }), 'managed-openai');
    await user.type(screen.getByRole('textbox', { name: 'Model ID' }), 'gpt-test');
    await user.type(screen.getByRole('textbox', { name: 'Display name' }), 'Managed GPT');
    await user.clear(screen.getByRole('textbox', { name: 'Base URL' }));
    await user.type(
      screen.getByRole('textbox', { name: 'Base URL' }),
      'https://provider.invalid/v1',
    );
    const credential = screen.getByLabelText('API key');
    await user.type(credential, 'profile-canary-secret');
    await user.click(screen.getByRole('checkbox', { name: 'Thinking support' }));
    await user.click(
      screen.getByRole('checkbox', { name: 'Use Ultra for highest reasoning effort' }),
    );
    await user.click(screen.getByRole('button', { name: 'Save' }));

    await waitFor(() => {
      expect(upsertModelProfile).toHaveBeenCalledWith(
        expect.objectContaining({
          profileId: null,
          provider: 'managed-openai',
          modelId: 'gpt-test',
          maxMapsToUltra: true,
          credential: 'profile-canary-secret',
          sourceRevision: 'fixture-models',
        }),
      );
    });
    expect(await screen.findByText('The Provider profile was saved and verified')).toBeVisible();
    expect(screen.queryByDisplayValue('profile-canary-secret')).not.toBeInTheDocument();
    expect(document.body).not.toHaveTextContent('profile-canary-secret');
  });
});
