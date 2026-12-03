use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Beam {
  pub(crate) cells: Vec<I16Vec2>,
  pub(crate) points: Vec<I16Vec2>,
}

impl Beam {
  const LIMIT: usize = 192;

  const OVERHANG: i16 = 2;

  pub(crate) fn lights(&self, cell: I16Vec2) -> bool {
    self.cells.contains(&cell)
  }

  pub(crate) fn spark() -> Result<Bitmap> {
    Bitmap::parse(
      "
      ..88..
      ..88..
      885588
      885588
      ..88..
      ..88..
      ",
    )
  }

  pub(crate) fn trace(tilts: &HashMap<I16Vec2, Tilt>) -> Self {
    let reach = House::GRID.size / 2 + Self::OVERHANG;

    let mut cell = Mirrors::ENTRY;

    let mut heading = Direction::Right;

    let mut cells = Vec::new();

    let mut points = vec![House::GRID.center(cell) - heading.vector() * reach];

    while House::GRID.contains(cell) && cells.len() < Self::LIMIT {
      cells.push(cell);

      if let Some(tilt) = tilts.get(&cell) {
        heading = tilt.reflect(heading);
        points.push(House::GRID.center(cell));
      }

      cell += heading.vector();
    }

    points.push(
      House::GRID.center(cell) - heading.vector() * (House::GRID.size - reach),
    );

    Self { cells, points }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn trace() {
    #[track_caller]
    fn case(
      tilts: &[((i16, i16), Tilt)],
      cells: &[(i16, i16)],
      points: &[(i16, i16)],
    ) {
      let beam = Beam::trace(
        &tilts
          .iter()
          .map(|((x, y), tilt)| (I16Vec2::new(*x, *y), *tilt))
          .collect(),
      );

      let pairs = |cells: &[I16Vec2]| {
        cells
          .iter()
          .map(|cell| (cell.x, cell.y))
          .collect::<Vec<(i16, i16)>>()
      };

      assert_eq!(
        (
          pairs(&beam.cells),
          pairs(&beam.points),
          beam.lights(I16Vec2::new(0, 4)),
          beam.lights(I16Vec2::new(0, 7)),
        ),
        (cells.to_vec(), points.to_vec(), true, false),
      );
    }

    case(
      &[((0, 4), Tilt::Fall)],
      &[(0, 4), (0, 3), (0, 2), (0, 1), (0, 0)],
      &[(-146, 12), (-132, 12), (-132, -98)],
    );

    case(
      &[((1, 4), Tilt::Rise), ((1, 6), Tilt::Rise)],
      &[
        (0, 4),
        (1, 4),
        (1, 5),
        (1, 6),
        (2, 6),
        (3, 6),
        (4, 6),
        (5, 6),
        (6, 6),
        (7, 6),
        (8, 6),
        (9, 6),
        (10, 6),
        (11, 6),
      ],
      &[(-146, 12), (-108, 12), (-108, 60), (146, 60)],
    );
  }
}
