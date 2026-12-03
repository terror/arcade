import { expect, test } from '@playwright/test';

import { Cabinet, catalog } from './support/arcade';

test('lists every game', async ({ page }) => {
  await page.goto('/');

  for (const game of catalog) {
    const tile = page.getByRole('link', { name: `Play ${game.name}` });

    await expect(tile).toContainText(game.description);
    await expect(tile.locator('img')).toHaveJSProperty('naturalWidth', 320);
  }
});

for (const game of catalog) {
  test(`opens ${game.name} from its tile`, async ({ page }) => {
    await page.goto('/');
    await page.getByRole('link', { name: `Play ${game.name}` }).click();

    await expect(page).toHaveURL(`/play/${game.slug}`);
    await expect(page.getByRole('heading', { name: game.name })).toBeVisible();

    const cabinet = new Cabinet(page, page.frameLocator('iframe'));

    await cabinet.ready();
    await cabinet.start();

    await page.getByRole('button', { name: 'Restart' }).click();

    await cabinet.ready();

    expect(cabinet.errors).toEqual([]);
  });
}

test('shows the best score on a tile', async ({ page }) => {
  await page.addInitScript(() =>
    localStorage.setItem('arcade.loom.best', '120')
  );
  await page.goto('/');

  await expect(page.getByRole('link', { name: 'Play Loom' })).toContainText(
    'Best 120'
  );
});

test('replays the tutorial on request', async ({ page }) => {
  await page.goto('/play/tumble');

  const cabinet = new Cabinet(page, page.frameLocator('iframe'));

  await cabinet.ready();
  await page.evaluate(() => localStorage.setItem('arcade.tumble.lesson', '99'));
  await page.getByRole('button', { name: 'Restart' }).click();
  await cabinet.ready();
  await cabinet.start();
  await cabinet.watch('lesson').toBe('');

  await page.getByRole('button', { name: 'How to play' }).click();
  await cabinet.ready();
  await cabinet.start();
  await cabinet.watch('lesson').toBe('1');
});

test('rejects an unknown game', async ({ page }) => {
  await page.goto('/play/foo');

  await expect(page.getByRole('heading', { name: 'Game over' })).toBeVisible();
});
