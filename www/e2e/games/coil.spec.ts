import { expect, test } from '../support/arcade';

test.use({ slug: 'coil' });

test('eats the first berry and grows', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('length').toBe(3);
  await cabinet.count('score').toBe(10);
  await cabinet.count('length').toBe(4);
});

test('turns, refuses to reverse, and crashes into the wall', async ({
  cabinet,
}) => {
  await cabinet.start();
  await cabinet.press('ArrowUp');
  await cabinet.watch('heading').toBe('up');
  await cabinet.press('ArrowDown');
  await cabinet.watch('phase').toBe('over');

  expect(await cabinet.status('heading')).toBe('up');

  await cabinet.start();
  await cabinet.watch('heading').toBe('right');
  await cabinet.count('length').toBe(3);
});

test('steers with a swipe', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.swipe(0, 150);
  await cabinet.watch('heading').toBe('down');
});
