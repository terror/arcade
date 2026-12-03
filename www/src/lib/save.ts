type Reader = Pick<Storage, 'getItem'>;

type Writer = Pick<Storage, 'setItem'>;

function key(slug: string, name: string): string {
  return `arcade.${slug}.${name}`;
}

export function best(slug: string, storage: Reader = localStorage): number {
  return Number(storage.getItem(key(slug, 'best'))) || 0;
}

export function relearn(slug: string, storage: Writer = localStorage) {
  storage.setItem(key(slug, 'lesson'), '0');
}
