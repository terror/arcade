import { test } from '../support/arcade';

test.use({ slug: 'loom' });

test('catches the first shuttle', async ({ cabinet }) => {
  await cabinet.start();

  let due = await cabinet.status('due');

  while (!due || due === 'none') {
    await cabinet.page.waitForTimeout(30);
    due = await cabinet.status('due');
  }

  await cabinet.press(`Arrow${due.charAt(0).toUpperCase()}${due.slice(1)}`);
  await cabinet.count('rows').toBe(1);
  await cabinet.count('tangles').toBe(0);
});

test('tangles on a stray press', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.press('ArrowUp');
  await cabinet.count('tangles').toBe(1);
});

test('tangles out when left alone and restarts', async ({ cabinet }) => {
  await cabinet.start();
  await cabinet.watch('phase', 40_000).toBe('over');
  await cabinet.count('tangles').toBe(3);

  await cabinet.start();
  await cabinet.count('tangles').toBe(0);
  await cabinet.count('rows').toBe(0);
});
