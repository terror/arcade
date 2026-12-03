import { type Cabinet, expect, test } from '../support/arcade';

test.use({ slug: 'rubble' });

async function miss(cabinet: Cabinet, lives: number) {
  await cabinet.hold('ArrowLeft', 1000);
  await cabinet.holding('ArrowRight', () => cabinet.count('lives').toBe(lives));
}

test('breaks bricks', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('score').toBe(0);
  await cabinet.count('score').toBeGreaterThan(0);
});

test('ends after three missed balls and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('lives').toBe(3);

  for (const lives of [2, 1, 0]) {
    await miss(cabinet, lives);
  }

  await cabinet.watch('phase').toBe('over');

  await cabinet.start();
  await cabinet.count('lives').toBe(3);
  await cabinet.count('score').toBe(0);

  expect(await cabinet.status('level')).toBe('1');
});
