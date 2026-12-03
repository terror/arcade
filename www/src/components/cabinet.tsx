import { Button } from '@/components/ui/button';
import { Kbd } from '@/components/ui/kbd';
import type { Game } from '@/lib/games';
import { relearn } from '@/lib/save';
import {
  ArrowLeft,
  CircleQuestionMark,
  Maximize,
  RotateCcw,
} from 'lucide-react';
import { useRef, useState } from 'react';
import { Link } from 'react-router';

export function Cabinet({ game }: { game: Game }) {
  const frame = useRef<HTMLIFrameElement>(null);
  const [session, setSession] = useState(0);

  return (
    <section className='mx-auto flex w-full max-w-[calc((100dvh-15rem)*4/3)] min-w-72 flex-col gap-4'>
      <div className='flex items-center justify-between gap-4'>
        <Button asChild variant='ghost' size='sm'>
          <Link to='/'>
            <ArrowLeft />
            Games
          </Link>
        </Button>
        <h1 className='font-display text-gold text-xl font-bold uppercase'>
          {game.name}
        </h1>
        <div className='flex gap-2'>
          <Button
            variant='outline'
            size='icon-sm'
            aria-label='How to play'
            onClick={() => {
              relearn(game.slug);
              setSession((session) => session + 1);
            }}
          >
            <CircleQuestionMark />
          </Button>
          <Button
            variant='outline'
            size='icon-sm'
            aria-label='Restart'
            onClick={() => setSession((session) => session + 1)}
          >
            <RotateCcw />
          </Button>
          <Button
            variant='outline'
            size='icon-sm'
            aria-label='Fullscreen'
            onClick={() => frame.current?.requestFullscreen()}
          >
            <Maximize />
          </Button>
        </div>
      </div>
      <div className='scanlines bg-void border-4 shadow-[0_0_64px_-16px_var(--ink-violet)]'>
        <iframe
          key={session}
          ref={frame}
          src={`/player.html?game=${game.slug}`}
          title={game.name}
          allow='fullscreen'
          className='block aspect-[4/3] w-full'
          onLoad={(event) => event.currentTarget.focus()}
        />
      </div>
      <ul className='text-muted-foreground flex flex-wrap justify-center gap-x-6 gap-y-2 text-sm'>
        {game.controls.map((control) => (
          <li key={control.input} className='flex items-center gap-2'>
            <Kbd className='h-6 px-2'>{control.input}</Kbd>
            {control.action}
          </li>
        ))}
        <li className='flex items-center gap-2'>
          <Kbd className='h-6 px-2'>M</Kbd>
          Mute
        </li>
      </ul>
      <ol className='font-display text-muted-foreground mx-auto flex list-decimal flex-col gap-1 pl-6 text-xs uppercase'>
        {game.lessons.map((lesson) => (
          <li key={lesson.text}>{lesson.text.replace('\n', ' ')}</li>
        ))}
      </ol>
    </section>
  );
}
