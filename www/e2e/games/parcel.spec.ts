import { test } from '../support/arcade';

test.use({ slug: 'parcel' });

test('flings the opening parcel down its chute', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('want').toBe('right');
  await cabinet.press('ArrowRight');
  await cabinet.count('sorted').toBe(1);
  await cabinet.count('errors').toBe(0);
  await cabinet.count('score').toBe(10);
});

test('mis-sorts a parcel flung the wrong way', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('want').toBe('right');
  await cabinet.press('ArrowLeft');
  await cabinet.count('errors').toBe(1);
  await cabinet.count('sorted').toBe(0);
});

test('jams the belt when left alone and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('want').toBe('right');
  await cabinet.press('ArrowRight');
  await cabinet.count('sorted').toBe(1);
  await cabinet.watch('want').toBe('left');
  await cabinet.press('ArrowUp');
  await cabinet.count('errors').toBe(1);
  await cabinet.watch('phase', 50_000).toBe('over');
  await cabinet.count('queue').toBe(6);

  await cabinet.start();
  await cabinet.count('sorted').toBe(0);
  await cabinet.count('errors').toBe(0);
});
