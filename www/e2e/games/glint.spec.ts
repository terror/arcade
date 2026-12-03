import { test } from '../support/arcade';

test.use({ slug: 'glint' });

test('lights the first seedling with one flip', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('beam').toBe(19);
  await cabinet.press('Space');
  await cabinet.count('beam').toBe(13);
  await cabinet.count('lit').toBe(1);
  await cabinet.count('bloomed').toBe(1);
  await cabinet.count('score').toBe(10);
});

test('moves the cursor', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('cursor').toBe('0,4');
  await cabinet.press('ArrowRight');
  await cabinet.watch('cursor').toBe('1,4');
});

test('flips a mirror with the pointer', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.pointing(-132, 84, () => cabinet.watch('cursor').toBe('0,7'));
  await cabinet.count('beam').toBe(4);
});

test('wilts three seedlings when idle and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('phase', 50_000).toBe('over');
  await cabinet.count('wilted').toBe(3);

  await cabinet.start();
  await cabinet.count('wilted').toBe(0);
  await cabinet.count('score').toBe(0);
});
