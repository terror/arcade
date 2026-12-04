use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
  Hold,
  Keys(&'static [Direction]),
  Release,
  Tap,
  Watch,
}

impl Cue {
  pub const CLIMB: Self = Self::Keys(&[Direction::Down, Direction::Up]);

  pub const SIDES: Self = Self::Keys(&[Direction::Left, Direction::Right]);

  pub const STEER: Self = Self::Keys(&Direction::ALL);

  pub(crate) fn caps(self) -> Vec<Cap> {
    match self {
      Self::Hold | Self::Release | Self::Tap => vec![Cap::Space],
      Self::Keys(directions) => {
        directions.iter().copied().map(Cap::Key).collect()
      }
      Self::Watch => Vec::new(),
    }
  }

  pub(crate) fn used(self, controls: &Controls) -> bool {
    match self {
      Self::Hold => controls.held,
      Self::Keys(directions) => {
        controls.pointer.is_some()
          || directions
            .iter()
            .any(|direction| Cap::Key(*direction).pressed(controls))
      }
      Self::Release => !controls.held,
      Self::Tap => controls.tap,
      Self::Watch => true,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn caps() {
    assert_eq!(
      [Cue::Hold, Cue::SIDES, Cue::Watch].map(Cue::caps),
      [
        vec![Cap::Space],
        vec![Cap::Key(Direction::Left), Cap::Key(Direction::Right)],
        Vec::new(),
      ],
    );
  }

  #[test]
  fn used() {
    #[track_caller]
    fn case(controls: Controls, expected: [bool; 5]) {
      assert_eq!(
        [Cue::Hold, Cue::SIDES, Cue::Release, Cue::Tap, Cue::Watch]
          .map(|cue| cue.used(&controls)),
        expected,
      );
    }

    case(Controls::default(), [false, false, true, false, true]);

    case(
      Controls {
        axis: Vec2::new(1.0, 0.0),
        held: true,
        ..default()
      },
      [true, true, false, false, true],
    );

    case(
      Controls {
        axis: Vec2::new(0.0, 1.0),
        tap: true,
        ..default()
      },
      [false, false, true, true, true],
    );

    case(
      Controls {
        pointer: Some(Vec2::ZERO),
        ..default()
      },
      [false, true, true, false, true],
    );
  }
}
