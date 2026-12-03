import { test } from '../support/arcade';

test.use({ slug: 'shove' });

test('shoves the opening crab overboard', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('critters').toBe(1);

  for (const moves of [1, 2, 3, 4]) {
    await cabinet.press('ArrowRight');
    await cabinet.count('moves').toBe(moves);
  }

  await cabinet.count('splashed').toBe(1);
  await cabinet.count('score').toBeGreaterThan(0);
  await cabinet.watch('frog').toBe('8,4');
});

test('hops one plank to the left', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('frog').toBe('4,4');
  await cabinet.press('ArrowLeft');
  await cabinet.watch('frog').toBe('3,4');
  await cabinet.count('moves').toBe(1);
});

test('waits until shoved overboard and restarts', async ({ cabinet }) => {
  await cabinet.start();

  for (let presses = 0; presses < 60; presses += 1) {
    const moves = Number(await cabinet.status('moves'));

    await cabinet.press('Space');
    await cabinet.count('moves').toBeGreaterThan(moves);

    if ((await cabinet.status('afloat')) === 'false') {
      break;
    }
  }

  await cabinet.watch('phase').toBe('over');
  await cabinet.watch('frog').toBe('-1,4');

  await cabinet.start();
  await cabinet.count('moves').toBe(0);
  await cabinet.watch('frog').toBe('4,4');
});
