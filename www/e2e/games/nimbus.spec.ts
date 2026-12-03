import { test } from '../support/arcade';

test.use({ slug: 'nimbus' });

test('rains on the planter below while idle', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('water').toBeLessThan(100);
  await cabinet.count('moist').toBeGreaterThan(50);
});

test('drifts right to the wall', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('x').toBe(0);

  await cabinet.holding('ArrowRight', async () => {
    await cabinet.count('x').toBeGreaterThan(20);
    await cabinet.count('x').toBe(140);
  });
});

test('refills over the pond', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('water').toBeLessThan(50);
  await cabinet.pointing(-140, 60, () => cabinet.count('water').toBe(100));
  await cabinet.count('x').toBe(-140);
});

test('parches the idle garden and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('phase', 60_000).toBe('over');
  await cabinet.count('dead').toBe(3);
  await cabinet.count('score').toBe(100);
  await cabinet.count('water').toBe(0);

  await cabinet.holding('ArrowLeft', async () => {
    await cabinet.start();
    await cabinet.count('dead').toBe(0);
    await cabinet.count('score').toBe(0);
    await cabinet.count('water').toBe(100);
  });
});
