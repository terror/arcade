import { test } from '../support/arcade';

test.use({ slug: 'barrage' });

test('shoots down drones', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('drones').toBe(32);

  await cabinet.holding('Space', () =>
    cabinet.count('score').toBeGreaterThan(0)
  );

  await cabinet.count('drones').toBeLessThan(32);
});

test('loses every ship to bombs and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('lives').toBe(3);
  await cabinet.watch('phase', 60_000).toBe('over');
  await cabinet.count('lives').toBe(0);

  await cabinet.start();
  await cabinet.count('lives').toBe(3);
  await cabinet.count('drones').toBe(32);
});
