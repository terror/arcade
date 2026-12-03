import {
  type FrameLocator,
  type Locator,
  type Page,
  expect,
} from '@playwright/test';
import { PNG } from 'pngjs';

import { palette } from './catalog';

export type Screen = {
  inks: string[];
  stray: number;
};

export class Cabinet {
  readonly canvas: Locator;
  readonly errors: string[] = [];

  constructor(
    readonly page: Page,
    root: Page | FrameLocator = page
  ) {
    this.canvas = root.locator('#arcade');

    page.on('pageerror', (error) => this.errors.push(error.message));

    page.on('console', (message) => {
      if (message.type() === 'error') {
        this.errors.push(message.text());
      }
    });
  }

  count(key: string) {
    return expect.poll(async () => Number(await this.status(key)), {
      message: `status \`${key}\``,
    });
  }

  async hold(key: string, milliseconds: number) {
    await this.holding(key, () => this.page.waitForTimeout(milliseconds));
  }

  async holding(key: string, during: () => Promise<unknown>) {
    await this.canvas.focus();
    await this.page.keyboard.down(key);

    try {
      await during();
    } finally {
      await this.page.keyboard.up(key);
    }
  }

  async pause() {
    await this.press('Escape');
  }

  async point(x: number, y: number) {
    const box = await this.canvas.boundingBox();

    if (!box) {
      throw new Error('canvas is not visible');
    }

    const scale = Math.min(box.width / 320, box.height / 240);

    return {
      x: box.x + box.width / 2 + x * scale,
      y: box.y + box.height / 2 - y * scale,
    };
  }

  async pointing(x: number, y: number, during: () => Promise<unknown>) {
    const point = await this.point(x, y);

    await this.page.mouse.move(point.x, point.y);
    await this.page.mouse.down();

    try {
      await during();
    } finally {
      await this.page.mouse.up();
    }
  }

  async press(key: string) {
    await this.canvas.press(key, { delay: 50 });
  }

  async ready() {
    await this.watch('phase').toBe('title');
  }

  async screen(): Promise<Screen> {
    const { data } = PNG.sync.read(await this.canvas.screenshot());

    const inks = new Set<string>();

    let stray = 0;

    for (let i = 0; i < data.length; i += 4) {
      const ink = palette.get(
        (data[i] << 16) | (data[i + 1] << 8) | data[i + 2]
      );

      if (ink) {
        inks.add(ink);
      } else {
        stray += 1;
      }
    }

    return { inks: [...inks].sort(), stray };
  }

  async start() {
    await this.press('Space');
    await this.watch('phase').toBe('playing');
  }

  async swipe(x: number, y: number) {
    const start = await this.point(0, 0);

    await this.page.mouse.move(start.x, start.y);
    await this.page.mouse.down();
    await this.page.waitForTimeout(100);
    await this.page.mouse.move(start.x + x, start.y + y, { steps: 8 });
    await this.page.waitForTimeout(100);
    await this.page.mouse.up();
  }

  async status(key: string) {
    return this.canvas.getAttribute(`data-${key}`);
  }

  async tap(x: number, y: number) {
    await this.pointing(x, y, () => this.page.waitForTimeout(100));
  }

  watch(key: string, timeout?: number) {
    return expect.poll(() => this.status(key), {
      message: `status \`${key}\``,
      timeout,
    });
  }
}
