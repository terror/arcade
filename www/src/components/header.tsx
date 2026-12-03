import { Link } from 'react-router';

export function Header() {
  return (
    <header className='bg-void border-b-2'>
      <div className='mx-auto flex w-full max-w-5xl items-center justify-between px-4 py-4'>
        <Link
          to='/'
          className='font-display flex items-center gap-3 text-2xl font-bold tracking-widest uppercase'
        >
          <span aria-hidden className='flex gap-1'>
            <span className='bg-cherry size-3' />
            <span className='bg-gold size-3' />
            <span className='bg-aqua size-3' />
          </span>
          Arcade
        </Link>
        <span className='font-display text-mist animate-blink text-xs uppercase motion-reduce:animate-none'>
          Free play
        </span>
      </div>
    </header>
  );
}
