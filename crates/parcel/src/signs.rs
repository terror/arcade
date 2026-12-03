use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Resource)]
pub(crate) struct Signs {
  pub(crate) down: Shape,
  pub(crate) left: Shape,
  pub(crate) right: Shape,
  pub(crate) up: Shape,
}

impl Signs {
  pub(crate) fn chute(self, shape: Shape) -> Option<Direction> {
    Direction::ALL
      .into_iter()
      .find(|direction| self.shape(*direction) == shape)
  }

  pub(crate) fn shape(self, direction: Direction) -> Shape {
    match direction {
      Direction::Down => self.down,
      Direction::Left => self.left,
      Direction::Right => self.right,
      Direction::Up => self.up,
    }
  }

  fn sign(&mut self, direction: Direction) -> &mut Shape {
    match direction {
      Direction::Down => &mut self.down,
      Direction::Left => &mut self.left,
      Direction::Right => &mut self.right,
      Direction::Up => &mut self.up,
    }
  }

  pub(crate) fn swap(&mut self, first: Direction, second: Direction) {
    let shapes = (self.shape(first), self.shape(second));

    *self.sign(first) = shapes.1;
    *self.sign(second) = shapes.0;
  }
}

impl Default for Signs {
  fn default() -> Self {
    Self {
      down: Shape::Star,
      left: Shape::Circle,
      right: Shape::Square,
      up: Shape::Triangle,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn swap() {
    let mut signs = Signs::default();

    signs.swap(Direction::Left, Direction::Up);

    assert_eq!(
      (signs, Shape::ALL.map(|shape| signs.chute(shape))),
      (
        Signs {
          down: Shape::Star,
          left: Shape::Triangle,
          right: Shape::Square,
          up: Shape::Circle,
        },
        [
          Some(Direction::Up),
          Some(Direction::Right),
          Some(Direction::Down),
          Some(Direction::Left),
        ],
      ),
    );
  }
}
