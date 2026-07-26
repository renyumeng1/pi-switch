import axe from 'axe-core';
import { expect, test, type Page, type TestInfo } from '@playwright/test';

interface AccessibilityViolation {
  id: string;
  impact: string | null;
  nodes: Array<{
    target: string[];
    failureSummary: string | null;
  }>;
}

async function seriousAccessibilityViolations(page: Page): Promise<AccessibilityViolation[]> {
  await page.addScriptTag({ content: axe.source });
  return page.evaluate(async () => {
    const axeRuntime = (
      globalThis as unknown as {
        axe: {
          run: (
            root: Document,
            options: { runOnly: { type: string; values: string[] } },
          ) => Promise<{
            violations: Array<{
              id: string;
              impact: string | null;
              nodes: Array<{ target: string[]; failureSummary: string | null }>;
            }>;
          }>;
        };
      }
    ).axe;
    const result = await axeRuntime.run(document, {
      runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa'] },
    });

    return result.violations
      .filter(({ impact }) => impact === 'serious' || impact === 'critical')
      .map(({ id, impact, nodes }) => ({
        id,
        impact,
        nodes: nodes.map(({ target, failureSummary }) => ({ target, failureSummary })),
      }));
  });
}

async function clippedInteractiveText(page: Page) {
  return page.evaluate(() =>
    Array.from(
      document.querySelectorAll<HTMLElement>(
        'button, a, select, h1, h2, [role="cell"], [role="columnheader"]',
      ),
    )
      .filter((element) => {
        const rect = element.getBoundingClientRect();
        const style = getComputedStyle(element);
        return rect.width > 0 && rect.height > 0 && style.visibility !== 'hidden';
      })
      .filter(
        (element) =>
          element.scrollWidth > element.clientWidth + 1 ||
          element.scrollHeight > element.clientHeight + 1,
      )
      .map((element) => ({
        tag: element.tagName,
        text: element.textContent?.trim().slice(0, 80) ?? '',
        className: element.className,
      })),
  );
}

async function expectStableViewport(page: Page) {
  const layout = await page.evaluate(() => ({
    bodyWidth: document.body.clientWidth,
    bodyScrollWidth: document.body.scrollWidth,
    bodyHeight: document.body.clientHeight,
    bodyScrollHeight: document.body.scrollHeight,
  }));

  expect(layout.bodyScrollWidth).toBe(layout.bodyWidth);
  expect(layout.bodyScrollHeight).toBe(layout.bodyHeight);
  expect(await clippedInteractiveText(page)).toEqual([]);
  expect(await seriousAccessibilityViolations(page)).toEqual([]);
}

async function attachViewport(page: Page, testInfo: TestInfo, name: string) {
  const path = testInfo.outputPath(`${name}.png`);
  await page.screenshot({ animations: 'disabled', path });
  await testInfo.attach(name, { path, contentType: 'image/png' });
}

test('standard light Chinese overview remains stable', async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== 'standard-light-zh');

  await page.goto('/?scenario=available');
  await expect(page.getByRole('heading', { level: 1, name: '概览' })).toBeVisible();
  await expect(page.getByRole('navigation', { name: '主导航' }).getByRole('link')).toHaveCount(11);
  await expect(page.locator('.sidebar')).toHaveCSS('width', '216px');
  await expect(page.locator('.context-header')).toHaveCSS('height', '44px');
  await expectStableViewport(page);
  await attachViewport(page, testInfo, 'overview-1280-light-zh');
});

test('standard light Chinese reasoning controls remain stable', async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== 'standard-light-zh');

  await page.goto('/models?scenario=available');
  await expect(page.getByRole('heading', { level: 1, name: '模型' })).toBeVisible();
  const reasoningEffort = page.getByRole('combobox', { name: '推理强度' });
  await expect(reasoningEffort).toHaveValue('medium');
  await expect(reasoningEffort.locator('option[value="max"]')).toHaveText('Max（最高）');
  const solRow = page.getByRole('row').filter({ hasText: 'gpt-5.6-sol' });
  await expect(solRow.getByText('支持 Ultra 推理', { exact: true })).toBeVisible();
  await solRow.getByRole('button', { name: '切换' }).click();
  await expect(reasoningEffort.locator('option[value="max"]')).toHaveText('Ultra');
  await expectStableViewport(page);
  await attachViewport(page, testInfo, 'models-1280-light-zh');
});

test('compact dark English model table remains stable', async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== 'compact-dark-en');

  await page.goto('/models?scenario=available');
  await expect(page.getByRole('heading', { level: 1, name: 'Models' })).toBeVisible();
  await expect(page.getByRole('cell', { name: /GPT 5\.4 Mini/ })).toBeVisible();
  await expect(page.locator('.sidebar')).toHaveCSS('width', '56px');
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  const solRow = page.getByRole('row').filter({ hasText: 'gpt-5.6-sol' });
  await expect(solRow.getByText('Ultra reasoning', { exact: true })).toBeVisible();
  await solRow.getByRole('button', { name: 'Switch' }).click();
  const reasoningEffort = page.getByRole('combobox', { name: 'Reasoning effort' });
  await expect(reasoningEffort.locator('option[value="max"]')).toHaveText('Ultra');
  await reasoningEffort.selectOption('max');
  await expect(page.getByText('Applied', { exact: true })).toBeVisible();
  await expectStableViewport(page);
  await attachViewport(page, testInfo, 'models-960-dark-en');
});

test.describe('deterministic capability states', () => {
  test.beforeEach(({ browserName }, testInfo) => {
    test.skip(
      testInfo.project.name !== 'compact-dark-en',
      `Capability fixtures run once with ${browserName}.`,
    );
  });

  const resourceStates = [
    ['missing', 'Pi was not detected'],
    ['checking', 'Reading the current state'],
    ['unsupported', 'The current state is read-only'],
    ['permissionDenied', 'This project has not granted write access'],
  ] as const;

  for (const [scenario, message] of resourceStates) {
    test(`${scenario} state reports its actual capability`, async ({ page }) => {
      await page.goto(`/packages?scenario=${scenario}`);
      await expect(page.getByText(message, { exact: true })).toBeVisible();
    });
  }

  test('recovery state is persistent and actionable', async ({ page }) => {
    await page.goto('/?scenario=recovery');
    const banner = page.getByRole('alert').filter({ hasText: 'The last operation did not finish' });
    await expect(banner).toBeVisible();
    await expect(banner.getByRole('link', { name: /Review recovery/ })).toBeVisible();
  });

  test('query failures use stable copy without implementation details', async ({ page }) => {
    await page.goto('/packages?scenario=error');
    await expect(
      page.getByText('Application state could not be loaded', { exact: true }),
    ).toBeVisible();
    await expect(page.locator('body')).not.toContainText('preview-diagnostic');
  });

  test('a deep route survives refresh and unknown routes recover', async ({ page }) => {
    await page.goto('/models?scenario=available');
    await page.reload();
    await expect(page.getByRole('heading', { level: 1, name: 'Models' })).toBeVisible();

    await page.goto('/not-a-route');
    await expect(page.getByRole('heading', { level: 1, name: 'Page not found' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Return to overview' })).toBeVisible();
  });
});
