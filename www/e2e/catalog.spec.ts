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

    test.describe('on first use', () => {
      test.use({ tutored: false });

      test('teaches step by step and remembers', async ({ cabinet }) => {
        await cabinet.start();
        await cabinet.watch('lesson').toBe('1');
        await cabinet.watch('coach').toBe('ask');

        for (const lesson of game.lessons) {
          if (lesson.goal) {
            expect(
              await cabinet.status(lesson.goal),
              lesson.goal
            ).not.toBeNull();
          }
        }

        await cabinet.press('Escape');
        await cabinet.watch('coach').toBe('idle');
        await cabinet.watch('lesson').toBe('');

        await cabinet.page.reload();
        await cabinet.ready();
        await cabinet.start();
        await cabinet.watch('lesson').toBe('');
        await cabinet.watch('coach').toBe('idle');
      });
    });

    test('has its own spec', () => {
      expect(
        existsSync(new URL(`games/${game.slug}.spec.ts`, import.meta.url))
      ).toBe(true);
    });
  });
}
