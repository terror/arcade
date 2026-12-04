use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Piece {
  pub(crate) origin: I16Vec2,
  pub(crate) tiles: Vec<(I16Vec2, Ink)>,
}

impl Piece {
  pub(crate) const INKS: [Ink; 5] =
    [Ink::Cherry, Ink::Gold, Ink::Aqua, Ink::Lime, Ink::Violet];

  const SHAPES: [[(i16, i16); 3]; 2] =
    [[(0, 1), (0, 0), (0, -1)], [(0, 1), (0, 0), (1, 0)]];

  const SPAWN: I16Vec2 = I16Vec2::new(3, 14);

  pub(crate) fn cells(&self) -> impl Iterator<Item = (I16Vec2, Ink)> + '_ {
    self
      .tiles
      .iter()
      .map(|(offset, ink)| (self.origin + *offset, *ink))
  }

  pub(crate) fn deal(rng: &mut Rng, level: u8) -> Self {
    let inks = &Self::INKS[..if level < 3 { 4 } else { 5 }];

    let shape = rng.pick(&Self::SHAPES).unwrap_or(Self::SHAPES[0]);

    Self {
      origin: Self::SPAWN,
      tiles: shape
        .into_iter()
        .map(|(x, y)| {
          (I16Vec2::new(x, y), rng.pick(inks).unwrap_or(Ink::Cherry))
        })
        .collect(),
    }
  }

  pub(crate) fn foot(&self) -> Option<I16Vec2> {
    self
      .cells()
      .map(|(cell, _)| cell)
      .min_by_key(|cell| (cell.y, (cell.x - self.origin.x).abs()))
  }

  pub(crate) fn mono(ink: Ink) -> Self {
    Self {
      origin: Self::SPAWN,
      tiles: Self::SHAPES[0]
        .into_iter()
        .map(|(x, y)| (I16Vec2::new(x, y), ink))
        .collect(),
    }
  }

  pub(crate) fn rotated(&self) -> Self {
    Self {
      origin: self.origin,
      tiles: self
        .tiles
        .iter()
        .map(|(offset, ink)| (I16Vec2::new(offset.y, -offset.x), *ink))
        .collect(),
    }
  }

  pub(crate) fn shifted(&self, delta: I16Vec2) -> Self {
    Self {
      origin: self.origin + delta,
      tiles: self.tiles.clone(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn deal() {
    #[track_caller]
    fn case(level: u8, inks: &[Ink]) {
      let mut rng = Rng::new(1);

      for _ in 0..50 {
        let piece = Piece::deal(&mut rng, level);

        assert_eq!(
          (
            piece.origin,
            piece.tiles.len(),
            piece.tiles.iter().all(|(_, ink)| inks.contains(ink)),
          ),
          (I16Vec2::new(3, 14), 3, true),
        );
      }
    }

    case(1, &Piece::INKS[..4]);
    case(3, &Piece::INKS);
  }

  #[test]
  fn moves() {
    let piece = Piece::mono(Ink::Cherry);

    let cells = |piece: &Piece| {
      piece
        .cells()
        .map(|(cell, _)| (cell.x, cell.y))
        .collect::<Vec<(i16, i16)>>()
    };

    assert_eq!(
      [
        cells(&piece),
        cells(&piece.rotated()),
        cells(&piece.shifted(I16Vec2::new(-1, -2))),
      ],
      [
        vec![(3, 15), (3, 14), (3, 13)],
        vec![(4, 14), (3, 14), (2, 14)],
        vec![(2, 13), (2, 12), (2, 11)],
      ],
    );

    assert_eq!(
      [piece.foot(), piece.rotated().foot()],
      [Some(I16Vec2::new(3, 13)), Some(I16Vec2::new(3, 14))],
    );
  }
}
