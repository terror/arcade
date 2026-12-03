use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
  pub columns: i16,
  pub rows: i16,
  pub size: i16,
}

impl Grid {
  pub fn cells(self) -> impl Iterator<Item = I16Vec2> {
    (0..self.rows).flat_map(move |row| {
      (0..self.columns).map(move |column| I16Vec2::new(column, row))
    })
  }

  #[must_use]
  pub fn center(self, cell: I16Vec2) -> I16Vec2 {
    (cell * 2 + 1 - self.extent()) * self.size / 2
  }

  #[must_use]
  pub fn contains(self, cell: I16Vec2) -> bool {
    cell.cmpge(I16Vec2::ZERO).all() && cell.cmplt(self.extent()).all()
  }

  fn extent(self) -> I16Vec2 {
    I16Vec2::new(self.columns, self.rows)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const GRID: Grid = Grid {
    columns: 3,
    rows: 2,
    size: 8,
  };

  #[test]
  fn cells() {
    assert_eq!(
      GRID.cells().collect::<Vec<I16Vec2>>(),
      [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)]
        .map(|(column, row)| I16Vec2::new(column, row)),
    );
  }

  #[test]
  fn center() {
    #[track_caller]
    fn case(column: i16, row: i16, expected: (i16, i16)) {
      assert_eq!(
        GRID.center(I16Vec2::new(column, row)),
        I16Vec2::new(expected.0, expected.1),
      );
    }

    case(0, 0, (-8, -4));
    case(1, 1, (0, 4));
    case(2, 0, (8, -4));
  }

  #[test]
  fn contains() {
    #[track_caller]
    fn case(column: i16, row: i16, expected: bool) {
      assert_eq!(GRID.contains(I16Vec2::new(column, row)), expected);
    }

    case(0, 0, true);
    case(2, 1, true);
    case(3, 1, false);
    case(2, 2, false);
    case(-1, 0, false);
    case(0, -1, false);
  }
}
