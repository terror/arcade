import { test } from '../support/arcade';

test.use({ slug: 'floe' });

test('cracks ice and eats the first fish', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('cracked').toBe(0);
  await cabinet.holding('ArrowRight', () => cabinet.count('fish').toBe(1));
  await cabinet.count('cracked').toBeGreaterThanOrEqual(3);
  await cabinet.count('score').toBe(10);
});

test('skates toward the pointer', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.pointing(60, 0, () => cabinet.count('fish').toBe(1));
  await cabinet.count('cracked').toBeGreaterThanOrEqual(3);
});

test('slides off the edge and restarts', async ({ cabinet }) => {
  await cabinet.start();

  await cabinet.holding('ArrowRight', () =>
    cabinet.watch('phase').toBe('over')
  );

  await cabinet.count('cracked').toBe(11);
  await cabinet.count('fish').toBe(1);

  await cabinet.start();
  await cabinet.count('cracked').toBe(0);
  await cabinet.count('fish').toBe(0);
  await cabinet.count('x').toBe(0);
});
