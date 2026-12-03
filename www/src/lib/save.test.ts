import { expect, test } from 'bun:test';

import { best, relearn } from './save';

function storage(entries: Record<string, string> = {}) {
  const items = new Map(Object.entries(entries));

  return {
    getItem: (key: string) => items.get(key) ?? null,
    items,
    setItem: (key: string, value: string) => void items.set(key, value),
  };
}

test('reads the best score', () => {
  const saved = storage({ 'arcade.foo.best': '120', 'arcade.bar.best': 'baz' });

  expect(['foo', 'bar', 'bob'].map((slug) => best(slug, saved))).toEqual([
    120, 0, 0,
  ]);
});

test('rewinds the tutorial', () => {
  const saved = storage({ 'arcade.foo.lesson': '3' });

  relearn('foo', saved);

  expect([...saved.items]).toEqual([['arcade.foo.lesson', '0']]);
});
