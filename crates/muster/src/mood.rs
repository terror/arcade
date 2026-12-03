#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Mood {
  Carried,
  Grazing,
  Penned(u8),
  Sulking,
}

impl Mood {
  pub(crate) fn herdable(self) -> bool {
    matches!(self, Self::Grazing | Self::Sulking)
  }

  pub(crate) fn loose(self) -> bool {
    !matches!(self, Self::Penned(_))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn flags() {
    #[track_caller]
    fn case(mood: Mood, expected: (bool, bool)) {
      assert_eq!((mood.herdable(), mood.loose()), expected);
    }

    case(Mood::Carried, (false, true));
    case(Mood::Grazing, (true, true));
    case(Mood::Penned(0), (false, false));
    case(Mood::Sulking, (true, true));
  }
}
