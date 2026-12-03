import { Route, Routes } from 'react-router';

import { Header } from './components/header.tsx';
import { Lobby } from './pages/lobby.tsx';
import { NotFound } from './pages/not-found.tsx';
import { Play } from './pages/play.tsx';

export default function App() {
  return (
    <div className='flex min-h-dvh flex-col'>
      <Header />
      <main className='mx-auto w-full max-w-5xl flex-1 px-4 py-8'>
        <Routes>
          <Route path='/' element={<Lobby />} />
          <Route path='/play/:slug' element={<Play />} />
          <Route path='*' element={<NotFound />} />
        </Routes>
      </main>
    </div>
  );
}
