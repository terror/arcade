import { type Cabinet, expect, test } from '../support/arcade';

test.use({ slug: 'loom' });

async function weave(cabinet: Cabinet) {
  let due = await cabinet.status('due');

  while (!due || due === 'none') {
    await cabinet.page.waitForTimeout(30);
    due = await cabinet.status('due');
  }

  await cabinet.press(`Arrow${due.charAt(0).toUpperCase()}${due.slice(1)}`);
  await cabinet.count('rows').toBe(1);
}

test('catches the first shuttle', async ({ cabinet }) => {
  await cabinet.start();
  await weave(cabinet);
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

test('remembers the best score', async ({ cabinet }) => {
  await cabinet.start();
  await weave(cabinet);
  await cabinet.watch('phase', 40_000).toBe('over');

  const score = await cabinet.status('score');

  expect(Number(score)).toBeGreaterThan(0);

  await cabinet.watch('best').toBe(score);
  await cabinet.count('plays').toBe(1);

  await cabinet.page.reload();
  await cabinet.ready();
  await cabinet.watch('best').toBe(score);
  await cabinet.count('plays').toBe(1);
});

test.describe('on first use', () => {
  test.use({ tutored: false });

  test('restarts instead of ending while practising', async ({ cabinet }) => {
    await cabinet.start();
    await cabinet.watch('coach').toBe('ask');

    await cabinet.holding('ArrowUp', () => cabinet.count('tangles').toBe(1));
    await cabinet.press('ArrowUp');
    await cabinet.count('tangles').toBe(2);
    await cabinet.press('ArrowUp');

    await cabinet.watch('coach').toBe('ask');
    await cabinet.count('tangles').toBe(0);
    await cabinet.watch('phase').toBe('playing');
    await cabinet.count('plays').toBe(0);
  });
});
