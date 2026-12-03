import { test } from '../support/arcade';

test.use({ slug: 'murmur' });

test('flies the leader to the right', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('x').toBe(0);

  await cabinet.holding('ArrowRight', () =>
    cabinet.count('x').toBeGreaterThan(20)
  );
});

test('recruits a stray by pointing at it', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('flock').toBe(12);

  await cabinet.pointing(96, -48, () =>
    cabinet.count('recruits').toBeGreaterThan(0)
  );
});

test('loses the idle flock to hawks and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('flock').toBe(12);
  await cabinet.count('flock').toBeLessThan(12);
  await cabinet.watch('phase', 60_000).toBe('over');
  await cabinet.count('flock').toBe(0);

  await cabinet.start();
  await cabinet.count('flock').toBe(12);
  await cabinet.count('time').toBeGreaterThan(140);
});
