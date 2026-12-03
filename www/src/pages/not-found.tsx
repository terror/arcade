import { Button } from '@/components/ui/button';
import { Link } from 'react-router';

export function NotFound() {
  return (
    <section className='flex flex-col items-center gap-6 py-24 text-center'>
      <h1 className='font-display text-cherry text-4xl font-bold uppercase'>
        Game over
      </h1>
      <p className='text-muted-foreground'>There is nothing to play here.</p>
      <Button asChild>
        <Link to='/'>Back to the games</Link>
      </Button>
    </section>
  );
}
