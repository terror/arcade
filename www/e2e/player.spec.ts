import { expect, test } from '@playwright/test';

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
