import { test } from '../support/arcade';

test.use({ slug: 'moth' });

test('lets go of the first lantern', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('latched').toBe('true');
  await cabinet.count('flights').toBe(0);
  await cabinet.hold('Space', 600);
  await cabinet.watch('latched').toBe('false');
  await cabinet.count('flights').toBe(1);
});

test('lets go with the pointer', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.pointing(0, 0, () => cabinet.watch('held').toBe('true'));
  await cabinet.watch('latched').toBe('false');
  await cabinet.count('flights').toBe(1);
});

test('falls into the dark and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.hold('Space', 600);
  await cabinet.count('flights').toBe(1);
  await cabinet.watch('phase').toBe('over');
  await cabinet.watch('latched').toBe('false');

  await cabinet.start();
  await cabinet.watch('latched').toBe('true');
  await cabinet.count('flights').toBe(0);
  await cabinet.count('height').toBe(0);
  await cabinet.count('score').toBe(0);
});
