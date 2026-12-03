import { Cabinet } from '@/components/cabinet';
import { findGame } from '@/lib/games';
import { useParams } from 'react-router';

import { NotFound } from './not-found.tsx';

export function Play() {
  const game = findGame(useParams().slug);

  return game ? <Cabinet key={game.slug} game={game} /> : <NotFound />;
}
