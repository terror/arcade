import { readFileSync } from 'node:fs';

import type { Game } from '../../src/lib/games';

function generated(name: string): string {
  return readFileSync(
    new URL(`../../src/generated/${name}`, import.meta.url),
    'utf8'
  );
}

export const catalog = JSON.parse(generated('catalog.json')) as Game[];

export const palette = new Map(
  [
    ...generated('palette.css').matchAll(/--ink-([a-z]+): #([0-9a-f]{6});/g),
  ].map(([, name, hex]) => [parseInt(hex, 16), name])
);
