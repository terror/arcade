import { GameTile } from '@/components/game-tile';
import { games } from '@/lib/games';

export function Lobby() {
  return (
    <section className='flex flex-col gap-6'>
      <h1 className='font-display text-gold text-sm uppercase'>
        Select a game
      </h1>
      <div className='grid gap-6 sm:grid-cols-2 lg:grid-cols-3'>
        {games.map((game) => (
          <GameTile key={game.slug} game={game} />
        ))}
      </div>
    </section>
  );
}
