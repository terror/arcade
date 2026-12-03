import { test } from '../support/arcade';

test.use({ slug: 'tumble' });

test('pops the matching opening pair', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('tiles').toBe(0);
  await cabinet.holding('ArrowDown', () => cabinet.count('score').toBe(60));
  await cabinet.count('tiles').toBe(0);
});

test('moves a piece sideways', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('column').toBe('3');
  await cabinet.press('ArrowLeft');
  await cabinet.watch('column').toBe('2');
});

test('fills the well and restarts', async ({ cabinet }) => {
  await cabinet.start();

  await cabinet.holding('ArrowDown', () =>
    cabinet.watch('phase', 80_000).toBe('over')
  );

  await cabinet.start();
  await cabinet.count('tiles').toBe(0);
  await cabinet.count('score').toBe(0);
});
