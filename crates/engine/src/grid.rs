use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
  pub columns: i16,
  pub rows: i16,
  pub size: i16,
}

impl Grid {
  #[must_use]
  pub fn cell(self, point: Vec2) -> Option<I16Vec2> {
    let cell = (point / f32::from(self.size) + self.extent().as_vec2() / 2.0)
      .floor()
      .as_i16vec2();

    Some(cell).filter(|cell| self.contains(*cell))
  }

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

  #[must_use]
  pub fn steer(self, cell: I16Vec2, controls: &Controls) -> I16Vec2 {
    controls
      .pointer
      .and_then(|pointer| self.cell(pointer))
      .unwrap_or_else(|| {
        let next =
          cell + controls.step.map_or(I16Vec2::ZERO, Direction::vector);

        if self.contains(next) { next } else { cell }
      })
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

  #[test]
  fn cell() {
    #[track_caller]
    fn case(x: f32, y: f32, expected: Option<(i16, i16)>) {
      let grid = Grid {
        columns: 4,
        rows: 2,
        size: 10,
      };

      assert_eq!(
        grid.cell(Vec2::new(x, y)).map(|cell| (cell.x, cell.y)),
        expected,
      );
    }

    case(-20.0, -10.0, Some((0, 0)));
    case(19.5, 9.5, Some((3, 1)));
    case(20.0, 0.0, None);
    case(-20.5, 0.0, None);
  }

  #[test]
  fn steer() {
    #[track_caller]
    fn case(controls: Controls, column: i16, expected: (i16, i16)) {
      let grid = Grid {
        columns: 4,
        rows: 2,
        size: 10,
      };

      let cell = grid.steer(I16Vec2::new(column, 0), &controls);

      assert_eq!((cell.x, cell.y), expected);
    }

    let step = |direction| Controls {
      step: Some(direction),
      ..default()
    };

    let pointer = |x, y| Controls {
      pointer: Some(Vec2::new(x, y)),
      step: Some(Direction::Left),
      ..default()
    };

    case(Controls::default(), 1, (1, 0));
    case(step(Direction::Right), 0, (1, 0));
    case(step(Direction::Right), 3, (3, 0));
    case(pointer(15.0, 5.0), 1, (3, 1));
    case(pointer(99.0, 99.0), 1, (0, 0));
  }
}
