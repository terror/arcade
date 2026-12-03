import { test } from '../support/arcade';

test.use({ slug: 'toggle' });

test('feeds the first gumball and fumbles the second', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('cup').toBe('');
  await cabinet.press('Space');
  await cabinet.count('drops').toBe(1);
  await cabinet.count('score').toBe(10);
  await cabinet.watch('cup').toBe('2');
  await cabinet.count('flips').toBe(3);
  await cabinet.count('strikes').toBe(0);
  await cabinet.press('Space');
  await cabinet.count('drops').toBe(2);
  await cabinet.watch('cup').toBe('3');
  await cabinet.count('flips').toBe(6);
  await cabinet.count('strikes').toBe(1);
});

test('slides the hopper by key and by pointer', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('chute').toBe(2);
  await cabinet.press('ArrowLeft');
  await cabinet.count('chute').toBe(1);
  await cabinet.pointing(80, 0, () => cabinet.count('chute').toBe(4));
});

test('drops by itself until three strikes and restarts', async ({
  cabinet,
}) => {
  await cabinet.start();
  await cabinet.watch('phase', 60_000).toBe('over');
  await cabinet.count('drops').toBe(4);
  await cabinet.count('strikes').toBe(3);

  await cabinet.start();
  await cabinet.count('drops').toBe(0);
  await cabinet.count('strikes').toBe(0);
});
