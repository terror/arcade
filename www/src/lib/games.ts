import catalog from '@/generated/catalog.json';

export type Game = (typeof catalog)[number];

export const games: Game[] = catalog;

export function findGame(slug: string | undefined): Game | undefined {
  return games.find((game) => game.slug === slug);
}
