import { existsSync } from 'node:fs';

import { catalog, expect, test } from './support/arcade';

for (const game of catalog) {
  test.describe(game.name, () => {
    test.use({ slug: game.slug });

    test('draws the title screen in the shared palette', async ({
      cabinet,
    }) => {
      const screen = await cabinet.screen();

      expect(screen.stray).toBe(0);
      expect(screen.inks).toEqual(expect.arrayContaining(['bone', 'void']));
      expect(screen.inks.length).toBeGreaterThanOrEqual(5);
    });

    test('starts, pauses, and resumes', async ({ cabinet }) => {
      await cabinet.start();
      await cabinet.pause();
      await cabinet.watch('paused').toBe('true');
      await cabinet.pause();
      await cabinet.watch('paused').toBe('false');
      await cabinet.watch('phase').toBe('playing');
    });

    test('has its own spec', () => {
      expect(
        existsSync(new URL(`games/${game.slug}.spec.ts`, import.meta.url))
      ).toBe(true);
    });
  });
}
