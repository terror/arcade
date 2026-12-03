use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rocket {
  pub(crate) heading: Direction,
  pub(crate) kind: Kind,
}

impl Rocket {
  const DAMP: f32 = 0.04;

  const DRENCH: f32 = 0.2;

  const DRY: u16 = 2;

  const FORK: f32 = 0.2;

  const FORKS: u16 = 5;

  pub(crate) fn clockwise(direction: Direction) -> Direction {
    match direction {
      Direction::Down => Direction::Left,
      Direction::Left => Direction::Up,
      Direction::Right => Direction::Down,
      Direction::Up => Direction::Right,
    }
  }

  pub(crate) fn deal(rng: &mut Rng, round: u16) -> Self {
    let heading = Self::heading(rng);

    let roll = rng.roll();

    let damp = (Self::DAMP * f32::from(round.saturating_sub(Self::DRY)))
      .min(Self::DRENCH);

    let kind = if roll < damp {
      Kind::Dud
    } else if round >= Self::FORKS && roll > 1.0 - Self::FORK {
      Kind::Fork
    } else {
      Kind::Plain
    };

    Self { heading, kind }
  }

  pub(crate) fn heading(rng: &mut Rng) -> Direction {
    rng.pick(&Direction::ALL).unwrap_or(Direction::Up)
  }

  pub(crate) fn prongs(self) -> Vec<Direction> {
    match self.kind {
      Kind::Dud => Vec::new(),
      Kind::Fork => vec![self.heading, Self::clockwise(self.heading)],
      Kind::Plain | Kind::Starter => vec![self.heading],
    }
  }

  pub(crate) fn turned(self) -> Self {
    Self {
      heading: Self::clockwise(self.heading),
      kind: self.kind,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn deal() {
    #[track_caller]
    fn case(round: u16, expected: [bool; 4]) {
      let mut rng = Rng::new(1);

      let kinds = (0..200)
        .map(|_| Rocket::deal(&mut rng, round).kind)
        .collect::<HashSet<Kind>>();

      assert_eq!(
        [Kind::Dud, Kind::Fork, Kind::Plain, Kind::Starter]
          .map(|kind| kinds.contains(&kind)),
        expected,
      );
    }

    case(1, [false, false, true, false]);
    case(2, [false, false, true, false]);
    case(3, [true, false, true, false]);
    case(5, [true, true, true, false]);
  }

  #[test]
  fn prongs() {
    #[track_caller]
    fn case(kind: Kind, expected: &[Direction]) {
      assert_eq!(
        Rocket {
          heading: Direction::Left,
          kind,
        }
        .prongs(),
        expected,
      );
    }

    case(Kind::Dud, &[]);
    case(Kind::Fork, &[Direction::Left, Direction::Up]);
    case(Kind::Plain, &[Direction::Left]);
    case(Kind::Starter, &[Direction::Left]);
  }

  #[test]
  fn turned() {
    let rocket = Rocket {
      heading: Direction::Up,
      kind: Kind::Fork,
    };

    let turns = iter::successors(Some(rocket), |rocket| Some(rocket.turned()))
      .skip(1)
      .take(4)
      .map(|rocket| (rocket.heading, rocket.kind))
      .collect::<Vec<(Direction, Kind)>>();

    assert_eq!(
      turns,
      [
        (Direction::Right, Kind::Fork),
        (Direction::Down, Kind::Fork),
        (Direction::Left, Kind::Fork),
        (Direction::Up, Kind::Fork),
      ],
    );
  }
}
