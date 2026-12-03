import { expect, test } from 'bun:test';

import { findGame } from './games';

test('finds a game by slug', () => {
  expect(findGame('rally')?.name).toBe('Rally');
});

test('returns undefined for an unknown slug', () => {
  expect(findGame('foo')).toBeUndefined();
});
