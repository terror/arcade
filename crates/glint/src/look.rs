use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Look {
  pub(crate) kind: Kind,
  pub(crate) mood: Mood,
  pub(crate) stage: Stage,
}

impl Look {
  const HEIGHT: u16 = 18;

  const POT: i16 = -5;

  const TOP: i16 = 4;

  const WIDTH: u16 = 14;

  const WIGGLE: f32 = 0.1;

  pub(crate) fn all() -> impl Iterator<Item = Self> {
    Kind::ALL.into_iter().flat_map(|kind| {
      Mood::ALL.into_iter().flat_map(move |mood| {
        Stage::ALL
          .into_iter()
          .map(move |stage| Self { kind, mood, stage })
      })
    })
  }

  pub(crate) fn frames(self) -> Result<[Bitmap; 2]> {
    let pot = self.mood.pot()?;

    let top = self.kind.top(self.stage)?;

    Ok(self.stage.sway().map(|shift| {
      let jitter = if self.mood == Mood::Frantic { shift } else { 0 };

      let mut bitmap = Bitmap::new(Self::WIDTH, Self::HEIGHT);
      bitmap.stamp(&top, shift, Self::TOP);
      bitmap.stamp(&pot, jitter, Self::POT);
      bitmap
    }))
  }

  pub(crate) fn period(self) -> f32 {
    if self.stage == Stage::Bloom {
      Self::WIGGLE
    } else {
      self.mood.period()
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn frames() {
    #[track_caller]
    fn case(
      mood: Mood,
      stage: Stage,
      expected: [(u16, u16, Ink); 2],
      period: f32,
    ) {
      let look = Look {
        kind: Kind::Seedling,
        mood,
        stage,
      };

      assert_eq!(
        (
          look
            .frames()
            .unwrap()
            .map(|frame| (frame.size(), frame.pixels().next())),
          look.period(),
        ),
        (
          expected.map(|pixel| (Vec2::new(14.0, 18.0), Some(pixel))),
          period,
        ),
      );
    }

    case(
      Mood::Calm,
      Stage::Sprout,
      [(4, 6, Ink::Lime), (5, 6, Ink::Lime)],
      0.6,
    );
    case(
      Mood::Calm,
      Stage::Bloom,
      [(3, 0, Ink::Orchid), (5, 0, Ink::Orchid)],
      0.1,
    );
    case(
      Mood::Spent,
      Stage::Wilt,
      [(4, 5, Ink::Slate), (4, 5, Ink::Slate)],
      1.0,
    );
    case(
      Mood::Frantic,
      Stage::Bud,
      [(6, 0, Ink::Orchid), (7, 0, Ink::Orchid)],
      0.1,
    );
  }

  #[test]
  fn all() {
    assert_eq!(
      (
        Look::all().count(),
        Look::all().filter_map(|look| look.frames().ok()).count(),
      ),
      (40, 40),
    );
  }
}
