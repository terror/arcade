import { test } from '../support/arcade';

test.use({ slug: 'muster' });

test('drives the opening sheep through the gate', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('sheep').toBe(1);
  await cabinet.holding('ArrowRight', () => cabinet.count('round').toBe(2));
  await cabinet.count('score').toBeGreaterThan(0);
});

test('runs toward the pointer', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('x').toBe(-120);
  await cabinet.pointing(100, 0, () => cabinet.count('x').toBeGreaterThan(0));
});

test('barks', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('barks').toBe(0);
  await cabinet.press('Space');
  await cabinet.count('barks').toBe(1);
});

test('loses the light three times and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('phase', 60_000).toBe('over');
  await cabinet.count('fails').toBe(3);

  await cabinet.start();
  await cabinet.count('round').toBe(1);
  await cabinet.count('fails').toBe(0);
  await cabinet.count('sheep').toBe(1);
});
