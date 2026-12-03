import { test } from '../support/arcade';

test.use({ slug: 'fuse' });

test('launches the opening chain untouched', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('chain').toBe(3);
  await cabinet.count('round').toBe(2);
  await cabinet.count('score').toBe(9);
});

test('turns the starter for a longer chain', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.press('Space');
  await cabinet.count('chain').toBe(6);
  await cabinet.count('score').toBe(36);
});

test('moves the cursor', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('cursor').toBe('3,3');
  await cabinet.press('ArrowRight');
  await cabinet.watch('cursor').toBe('4,3');
});

test('turns a pointed rocket', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.pointing(-12, 36, () => cabinet.watch('cursor').toBe('3,4'));
  await cabinet.count('chain').toBe(9);
  await cabinet.count('score').toBe(81);
});
