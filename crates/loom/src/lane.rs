use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lane {
  pub(crate) ink: Ink,
  pub(crate) lead: f32,
  pub(crate) period: f32,
  pub(crate) side: Direction,
}

impl Lane {
  pub(crate) const ALL: [Self; 4] = [
    Self {
      ink: Ink::Cherry,
      lead: 5.5,
      period: 3.0,
      side: Direction::Left,
    },
    Self {
      ink: Ink::Aqua,
      lead: 5.5,
      period: 4.0,
      side: Direction::Right,
    },
    Self {
      ink: Ink::Lime,
      lead: 3.0,
      period: 5.0,
      side: Direction::Up,
    },
    Self {
      ink: Ink::Violet,
      lead: 3.0,
      period: 7.0,
      side: Direction::Down,
    },
  ];

  pub(crate) fn depth(self) -> f32 {
    3.0 + self.period / 10.0
  }

  pub(crate) fn entry(self, beat: f32) -> f32 {
    ((beat + self.lead) / self.period).ceil() * self.period
  }

  pub(crate) fn point(self, beats: f32) -> Vec2 {
    Bench::CENTER + self.side.vector().as_vec2() * beats * Bench::PACE
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn entry() {
    #[track_caller]
    fn case(lane: usize, beat: f32, expected: f32) {
      assert_eq!(Lane::ALL[lane].entry(beat), expected);
    }

    case(0, 0.0, 6.0);
    case(1, 24.5, 32.0);
    case(2, 40.0, 45.0);
    case(3, 39.0, 42.0);
  }

  #[test]
  fn point() {
    #[track_caller]
    fn case(lane: usize, beats: f32, expected: (f32, f32)) {
      assert_eq!(
        Lane::ALL[lane].point(beats),
        Vec2::new(expected.0, expected.1),
      );
    }

    case(0, 3.0, (-72.0, 10.0));
    case(1, 5.5, (132.0, 10.0));
    case(2, 3.0, (0.0, 82.0));
    case(3, -0.5, (0.0, 22.0));
  }
}
