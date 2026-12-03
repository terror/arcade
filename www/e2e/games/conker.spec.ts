import { test } from '../support/arcade';

test.use({ slug: 'conker' });

test('runs right', async ({ cabinet }) => {
  await cabinet.start();

  await cabinet.holding('ArrowRight', () =>
    cabinet.count('x').toBeGreaterThan(20)
  );
});

test('runs toward the pointer', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.pointing(-80, 0, () => cabinet.count('x').toBeLessThan(-20));
});

test('loses every heart while idle and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('hearts').toBe(3);
  await cabinet.count('hearts').toBeLessThan(3);
  await cabinet.watch('phase', 40_000).toBe('over');
  await cabinet.count('hearts').toBe(0);
  await cabinet.count('score').toBe(0);

  await cabinet.start();
  await cabinet.count('hearts').toBe(3);
  await cabinet.count('score').toBe(0);
});
