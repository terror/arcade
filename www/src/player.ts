import init, { play } from '@/lib/arcade-wasm/arcade.js';

import './player.css';

declare global {
  interface Window {
    audio?: AudioContext;
  }
}

function unlock() {
  window.audio ??= new AudioContext();
  void window.audio.resume();
}

window.addEventListener('keydown', unlock);
window.addEventListener('pointerdown', unlock);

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
