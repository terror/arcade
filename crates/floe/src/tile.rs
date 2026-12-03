use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Tile {
  Cracked,
  Solid,
}

impl Tile {
  const CRACKS: [[(i16, i16); 2]; 3] =
    [[(-5, 3), (-1, 0)], [(-1, 0), (1, -4)], [(-1, 0), (4, 2)]];

  pub(crate) fn bitmap(self, warm: bool) -> Bitmap {
    let (ink, crack) = if warm {
      (Ink::Aqua, Ink::Azure)
    } else {
      (Ink::Bone, Ink::Slate)
    };

    let size = Sea::GRID.size.unsigned_abs();

    let mut bitmap = Art::brick(size, size, ink);

    if self == Self::Cracked {
      for [from, to] in Self::CRACKS {
        bitmap.line(I16Vec2::from(from), I16Vec2::from(to), crack);
      }
    }

    bitmap
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn bitmap() {
    #[track_caller]
    fn case(tile: Tile, warm: bool, ink: Ink, expected: usize) {
      let bitmap = tile.bitmap(warm);

      assert_eq!(
        (
          bitmap.size(),
          bitmap.pixels().filter(|pixel| pixel.2 == ink).count(),
        ),
        (Vec2::splat(12.0), expected),
      );
    }

    case(Tile::Solid, false, Ink::Slate, 0);
    case(Tile::Cracked, false, Ink::Slate, 14);
    case(Tile::Solid, true, Ink::Aqua, 100);
    case(Tile::Cracked, true, Ink::Aqua, 86);
  }
}
