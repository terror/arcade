use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cup(pub(crate) u8);

impl Cup {
  pub(crate) const BLINK: f32 = 0.7;

  pub(crate) const COUNT: u8 = 6;

  pub(crate) const INKS: [Ink; 3] = [Ink::Cherry, Ink::Gold, Ink::Aqua];

  const PITCH: i16 = 40;

  const REACH: i16 = 100;

  const THROAT: i16 = 4;

  const Y: i16 = -82;

  pub(crate) fn ink(self) -> Ink {
    Self::INKS[usize::from(self.0) % Self::INKS.len()]
  }

  pub(crate) fn mouth(self) -> Vec2 {
    (self.seat() + I16Vec2::new(0, Self::THROAT)).as_vec2()
  }

  pub(crate) fn seat(self) -> I16Vec2 {
    I16Vec2::new(i16::from(self.0) * Self::PITCH - Self::REACH, Self::Y)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn places() {
    #[track_caller]
    fn case(index: u8, expected: (Ink, (i16, i16), (f32, f32))) {
      let cup = Cup(index);

      assert_eq!(
        (
          cup.ink(),
          (cup.seat().x, cup.seat().y),
          (cup.mouth().x, cup.mouth().y),
        ),
        expected,
      );
    }

    case(0, (Ink::Cherry, (-100, -82), (-100.0, -78.0)));
    case(2, (Ink::Aqua, (-20, -82), (-20.0, -78.0)));
    case(4, (Ink::Gold, (60, -82), (60.0, -78.0)));
  }
}
