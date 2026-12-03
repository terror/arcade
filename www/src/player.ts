import init, { play } from '@/lib/arcade-wasm/arcade.js';

import './player.css';

const status = document.getElementById('status') as HTMLElement;

try {
  await init();
  play(new URLSearchParams(window.location.search).get('game') ?? '');
  status.remove();
  document.getElementById('arcade')?.focus();
} catch (error) {
  status.removeAttribute('aria-label');
  status.textContent = error instanceof Error ? error.message : String(error);
}
