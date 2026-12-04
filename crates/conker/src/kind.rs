use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Kind {
  Husk,
  Wasp,
}

impl Kind {
  pub(crate) fn beat(self) -> f32 {
    match self {
      Self::Husk => 0.4,
      Self::Wasp => 0.1,
    }
  }

  pub(crate) fn drag(self) -> f32 {
    match self {
      Self::Husk => 1.0,
      Self::Wasp => 3.0,
    }
  }

  pub(crate) fn frames(self) -> Result<[Bitmap; 2]> {
    let frames = match self {
      Self::Husk => [
        "
        .....9.....
        .9..aaa..9.
        ..aaaaaaa..
        ..a9aaaaa..
        .aa0aaa0aa.
        9aaaaaaaaa9
        .aaaaaaaaa.
        ..aa000aa..
        ..aaaaaaa..
        .9..aaa..9.
        .....9.....
        ",
        "
        ...........
        9...aaa...9
        .9aaaaaaa9.
        ..a9aaaaa..
        .aa0aaa0aa.
        .aaaaaaaaa.
        .aaaaaaaaa.
        ..aa000aa..
        .9aaaaaaa9.
        9...aaa...9
        ...........
        ",
      ],
      Self::Wasp => [
        "
        .55....55.
        5445..5445
        .54888845.
        ..808808..
        ..888888..
        ..ffffff..
        ...8888...
        ....55....
        ",
        "
        ..........
        ..........
        5558888555
        4480880844
        .48888884.
        ..ffffff..
        ...8888...
        ....55....
        ",
      ],
    };

    let [first, second] = frames;

    Ok([Bitmap::parse(first)?, Bitmap::parse(second)?])
  }

  pub(crate) fn ink(self) -> Ink {
    match self {
      Self::Husk => Ink::Lime,
      Self::Wasp => Ink::Gold,
    }
  }

  pub(crate) fn points(self) -> u32 {
    match self {
      Self::Husk => 30,
      Self::Wasp => 10,
    }
  }

  pub(crate) fn radius(self) -> f32 {
    match self {
      Self::Husk => 6.0,
      Self::Wasp => 5.0,
    }
  }

  pub(crate) fn speed(self, stage: u8) -> f32 {
    let stage = f32::from(stage);

    match self {
      Self::Husk => 18.0 + 2.0 * stage,
      Self::Wasp => 26.0 + 3.5 * stage,
    }
  }

  pub(crate) fn spot(self) -> Spot {
    Spot(match self {
      Self::Husk => "husk",
      Self::Wasp => "wasp",
    })
  }

  pub(crate) fn threshold(self) -> f32 {
    match self {
      Self::Husk => 180.0,
      Self::Wasp => 120.0,
    }
  }

  pub(crate) fn weave(self) -> f32 {
    match self {
      Self::Husk => 0.0,
      Self::Wasp => 0.6,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn traits() {
    #[track_caller]
    fn case(kind: Kind, expected: ([f32; 6], Ink, u32, [Vec2; 2], &str)) {
      assert_eq!(
        (
          [
            kind.beat(),
            kind.drag(),
            kind.radius(),
            kind.speed(2),
            kind.threshold(),
            kind.weave(),
          ],
          kind.ink(),
          kind.points(),
          kind.frames().unwrap().map(|frame| frame.size()),
          kind.spot().0,
        ),
        expected,
      );
    }

    case(
      Kind::Husk,
      (
        [0.4, 1.0, 6.0, 22.0, 180.0, 0.0],
        Ink::Lime,
        30,
        [Vec2::splat(11.0); 2],
        "husk",
      ),
    );

    case(
      Kind::Wasp,
      (
        [0.1, 3.0, 5.0, 33.0, 120.0, 0.6],
        Ink::Gold,
        10,
        [Vec2::new(10.0, 8.0); 2],
        "wasp",
      ),
    );
  }
}
