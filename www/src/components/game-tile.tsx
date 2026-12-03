import {
  Card,
  CardDescription,
  CardHeader,
  CardTitle,
} from '@/components/ui/card';
import type { Game } from '@/lib/games';
import { best } from '@/lib/save';
import { Link } from 'react-router';

export function GameTile({ game }: { game: Game }) {
  const record = best(game.slug);

  return (
    <Link
      to={`/play/${game.slug}`}
      className='group block outline-none'
      aria-label={`Play ${game.name}`}
    >
      <Card className='group-hover:border-gold group-focus-visible:border-gold gap-0 overflow-hidden border-2 py-0 shadow-none transition-transform group-hover:-translate-y-1 group-focus-visible:-translate-y-1 motion-reduce:transition-none'>
        <div className='relative border-b-2'>
          <img
            src={game.cover}
            alt=''
            width={320}
            height={240}
            className='pixelated aspect-[4/3] w-full'
          />
          <span className='font-display bg-gold text-void absolute right-2 bottom-2 px-2 py-1 text-xs font-bold uppercase opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100'>
            Play
          </span>
        </div>
        <CardHeader className='gap-2 p-4'>
          <div className='flex items-baseline justify-between gap-2'>
            <CardTitle className='font-display text-lg uppercase'>
              {game.name}
            </CardTitle>
            {record > 0 && (
              <span className='font-display text-gold text-xs uppercase'>
                Best {record}
              </span>
            )}
          </div>
          <CardDescription>{game.description}</CardDescription>
        </CardHeader>
      </Card>
    </Link>
  );
}
