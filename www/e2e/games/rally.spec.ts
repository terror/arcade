import { expect, test } from '../support/arcade';

test.use({ slug: 'rally' });

test('plays a point', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('player').toBe('0');
  await cabinet.watch('cpu').toBe('0');

  await cabinet.holding('KeyW', () =>
    expect
      .poll(
        async () =>
          Number(await cabinet.status('player')) +
          Number(await cabinet.status('cpu')),
        { timeout: 60_000 }
      )
      .toBeGreaterThan(0)
  );
});
