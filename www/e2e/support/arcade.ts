import { test as base, expect } from '@playwright/test';

import { Cabinet } from './cabinet';

export { catalog } from './catalog';

export const test = base.extend<{ cabinet: Cabinet; slug: string }>({
  cabinet: async ({ page, slug }, provide) => {
    if (!slug) {
      throw new Error("no game selected: add `test.use({ slug: 'foo' })`");
    }

    const cabinet = new Cabinet(page);

    await page.goto(`/player.html?game=${slug}`);
    await cabinet.ready();
    await provide(cabinet);

    expect(cabinet.errors).toEqual([]);
  },
  slug: ['', { option: true }],
});

export { Cabinet, expect };
