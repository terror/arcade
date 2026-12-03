import { test } from '../support/arcade';

test.use({ slug: 'topiary' });

test('snips the stray leaf under the shears', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('snips').toBe(0);

  await cabinet.holding('Space', () =>
    cabinet.count('snips').toBeGreaterThan(0)
  );
});

test('sweeps the shears along a stray row', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.holding('Space', () => cabinet.hold('ArrowRight', 500));
  await cabinet.count('snips').toBeGreaterThan(3);
});

test('snips under the pointer', async ({ cabinet }) => {
  await cabinet.start();

  await cabinet.pointing(0, -36, () =>
    cabinet.count('snips').toBeGreaterThan(0)
  );
});

test('is sacked for idling and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.count('strikes').toBe(0);
  await cabinet.watch('phase', 60_000).toBe('over');
  await cabinet.count('strikes').toBe(2);
  await cabinet.count('round').toBe(2);
  await cabinet.count('score').toBe(0);
  await cabinet.count('snips').toBe(0);

  await cabinet.start();
  await cabinet.count('snips').toBe(0);
  await cabinet.count('strikes').toBe(0);
  await cabinet.count('round').toBe(1);
});
