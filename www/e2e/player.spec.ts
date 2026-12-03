import { expect, test } from '@playwright/test';

import { Cabinet } from './support/arcade';

test('centres a spinner while the game loads', async ({ page }) => {
  let release = () => {};

  const held = new Promise<void>((resolve) => {
    release = resolve;
  });

  await page.route('**/*.wasm', async (route) => {
    await held;
    await route.continue();
  });

  await page.goto('/player.html?game=rally');

  const spinner = page.getByRole('status', { name: 'Loading' }).locator('span');

  await expect(spinner).toBeVisible();

  const box = await spinner.boundingBox();
  const viewport = page.viewportSize();

  expect([
    Math.round((box?.x ?? 0) + (box?.width ?? 0) / 2),
    Math.round((box?.y ?? 0) + (box?.height ?? 0) / 2),
  ]).toEqual([(viewport?.width ?? 0) / 2, (viewport?.height ?? 0) / 2]);

  release();

  await expect(spinner).toHaveCount(0);
  await expect(page.locator('#arcade')).toHaveAttribute('data-phase', 'title');
});

test('plays sounds until muted', async ({ page }) => {
  await page.addInitScript(() => {
    const start = OscillatorNode.prototype.start;

    localStorage.setItem('arcade.rally.lesson', '99');

    OscillatorNode.prototype.start = function (when) {
      const root = document.documentElement;

      root.dataset.notes = String(Number(root.dataset.notes ?? 0) + 1);

      start.call(this, when);
    };
  });

  await page.goto('/player.html?game=rally');

  const cabinet = new Cabinet(page);

  await cabinet.ready();
  await cabinet.watch('muted').toBe('false');
  await cabinet.start();
  await cabinet.watch('sound').toBe('start');
  await cabinet.count('sounds').toBe(1);
  await expect(page.locator('html')).toHaveAttribute('data-notes', '3');

  await cabinet.press('KeyM');
  await cabinet.watch('muted').toBe('true');
  await cabinet.pause();
  await cabinet.watch('paused').toBe('true');
  await cabinet.count('sounds').toBe(1);

  await page.reload();
  await cabinet.ready();
  await cabinet.watch('muted').toBe('true');
});
