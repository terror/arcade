use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Critter {
  pub(crate) cell: I16Vec2,
  pub(crate) dazed: bool,
  pub(crate) id: u32,
  pub(crate) kind: Kind,
}

impl Critter {
  pub(crate) fn resting(self, beats: u32) -> bool {
    self.dazed || (self.kind == Kind::Turtle && !beats.is_multiple_of(2))
  }

  pub(crate) fn steps(self, frog: I16Vec2) -> impl Iterator<Item = I16Vec2> {
    let delta = frog - self.cell;

    let across = I16Vec2::new(delta.x.signum(), 0);

    let along = I16Vec2::new(0, delta.y.signum());

    let steps = if delta.x.abs() >= delta.y.abs() {
      [across, along]
    } else {
      [along, across]
    };

    steps.into_iter().filter(|step| *step != I16Vec2::ZERO)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn critter(x: i16, y: i16, kind: Kind) -> Critter {
    Critter {
      cell: I16Vec2::new(x, y),
      dazed: false,
      id: 0,
      kind,
    }
  }

  #[test]
  fn resting() {
    #[track_caller]
    fn case(dazed: bool, kind: Kind, beats: u32, expected: bool) {
      let critter = Critter {
        dazed,
        ..critter(0, 0, kind)
      };

      assert_eq!(critter.resting(beats), expected);
    }

    case(false, Kind::Crab, 1, false);
    case(true, Kind::Crab, 1, true);
    case(false, Kind::Turtle, 1, true);
    case(false, Kind::Turtle, 2, false);
  }

  #[test]
  fn steps() {
    #[track_caller]
    fn case(x: i16, y: i16, expected: &[(i16, i16)]) {
      assert_eq!(
        critter(x, y, Kind::Crab)
          .steps(I16Vec2::new(4, 4))
          .map(|step| (step.x, step.y))
          .collect::<Vec<(i16, i16)>>(),
        expected,
      );
    }

    case(7, 4, &[(-1, 0)]);
    case(4, 1, &[(0, 1)]);
    case(6, 6, &[(-1, 0), (0, -1)]);
    case(3, 8, &[(0, -1), (1, 0)]);
  }
}
