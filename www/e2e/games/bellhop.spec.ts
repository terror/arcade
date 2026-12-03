import { test } from '../support/arcade';

test.use({ slug: 'bellhop' });

test('fetches and delivers the opening guest', async ({ cabinet }) => {
  await cabinet.start();

  for (const goal of [2, 3, 4]) {
    await cabinet.press('ArrowUp');
    await cabinet.count('goal').toBe(goal);
  }

  await cabinet.count('floor').toBe(4);
  await cabinet.count('riding').toBe(1);

  for (const goal of [3, 2, 1]) {
    await cabinet.press('ArrowDown');
    await cabinet.count('goal').toBe(goal);
  }

  await cabinet.count('delivered').toBe(1);
  await cabinet.count('score').toBeGreaterThan(0);
});

test('runs the express to the top and back', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.press('Space');
  await cabinet.count('floor').toBe(6);
  await cabinet.press('Space');
  await cabinet.count('floor').toBe(1);
});

test('lets three guests storm off and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('phase', 60_000).toBe('over');
  await cabinet.count('stormed').toBe(3);

  await cabinet.start();
  await cabinet.count('stormed').toBe(0);
  await cabinet.count('delivered').toBe(0);
  await cabinet.count('floor').toBe(1);
});
