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

  pub(crate) fn echo(self, controls: &Controls) -> Option<Direction> {
    let Self::Keys(directions) = self else {
      return None;
    };

    [controls.turn, controls.step]
      .into_iter()
      .flatten()
      .find(|direction| directions.contains(direction))
      .or_else(|| {
        directions
          .iter()
          .copied()
          .find(|direction| Cap::Key(*direction).pressed(controls))
      })
  }

  pub(crate) fn latches(self) -> bool {
    matches!(self, Self::Keys(_) | Self::Tap)
  }

  pub(crate) fn replay(self, controls: &mut Controls, echo: Option<Direction>) {
    match self {
      Self::Keys(_) => {
        controls.step = controls.step.or(echo);
        controls.turn = controls.turn.or(echo);
      }
      Self::Tap => controls.tap = true,
      Self::Hold | Self::Release | Self::Watch => {}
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
  fn echo() {
    #[track_caller]
    fn case(controls: Controls, expected: [Option<Direction>; 2]) {
      assert_eq!(
        [Cue::SIDES, Cue::Tap].map(|cue| cue.echo(&controls)),
        expected,
      );
    }

    case(Controls::default(), [None, None]);

    case(
      Controls {
        axis: Vec2::new(1.0, 1.0),
        ..default()
      },
      [Some(Direction::Right), None],
    );

    case(
      Controls {
        axis: Vec2::new(1.0, 0.0),
        turn: Some(Direction::Left),
        ..default()
      },
      [Some(Direction::Left), None],
    );

    case(
      Controls {
        step: Some(Direction::Up),
        ..default()
      },
      [None, None],
    );
  }

  #[test]
  fn replay() {
    #[track_caller]
    fn case(cue: Cue, expected: (bool, Controls)) {
      let mut controls = Controls::default();

      cue.replay(&mut controls, Some(Direction::Left));

      assert_eq!((cue.latches(), controls), expected);
    }

    case(Cue::Hold, (false, Controls::default()));

    case(
      Cue::SIDES,
      (
        true,
        Controls {
          step: Some(Direction::Left),
          turn: Some(Direction::Left),
          ..default()
        },
      ),
    );

    case(
      Cue::Tap,
      (
        true,
        Controls {
          tap: true,
          ..default()
        },
      ),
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
