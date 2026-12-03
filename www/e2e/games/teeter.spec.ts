import { test } from '../support/arcade';

test.use({ slug: 'teeter' });

test('topples an untended tower and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('lean').toBeGreaterThan(3);
  await cabinet.watch('phase', 40_000).toBe('over');
  await cabinet.count('stack').toBe(0);
  await cabinet.count('score').toBe(4);

  await cabinet.start();
  await cabinet.count('stack').toBe(3);
  await cabinet.count('score').toBe(0);
});

test('swings the tower left by driving right', async ({ cabinet }) => {
  await cabinet.start();

  await cabinet.holding('ArrowRight', async () => {
    await cabinet.count('x').toBeGreaterThan(0);
    await cabinet.count('lean').toBeLessThan(3);
  });
});

test('rides toward the pointer', async ({ cabinet }) => {
  await cabinet.start();

  await cabinet.pointing(-120, 0, async () => {
    await cabinet.count('x').toBeLessThan(0);
    await cabinet.count('lean').toBeGreaterThan(3);
  });
});
