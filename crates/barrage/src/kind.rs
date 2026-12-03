use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Kind {
  Dart,
  Orb,
  Spinner,
}

impl Kind {
  pub(crate) fn frames(self) -> Result<[Bitmap; 2]> {
    let frames = match self {
      Self::Dart => [
        "
        99......99
        999....999
        .999..999.
        ..999999..
        ...9559...
        ...9999...
        ....99....
        ....99....
        ",
        "
        ..........
        99......99
        9999..9999
        .99999999.
        ...9559...
        ...9999...
        ....99....
        ....99....
        ",
      ],
      Self::Orb => [
        "
        ..777777..
        .77....77.
        77.8888.77
        77.8558.77
        77.8558.77
        77.8888.77
        .77....77.
        ..777777..
        ",
        "
        ..........
        ..777777..
        .77888877.
        .78855887.
        .78855887.
        .77888877.
        ..777777..
        ..........
        ",
      ],
      Self::Spinner => [
        "
        ....bb....
        ....bb....
        ...bccb...
        bbbc55cbbb
        bbbc55cbbb
        ...bccb...
        ....bb....
        ....bb....
        ",
        "
        bb......bb
        .bb....bb.
        ..bbccbb..
        ...c55c...
        ...c55c...
        ..bbccbb..
        .bb....bb.
        bb......bb
        ",
      ],
    };

    let [first, second] = frames;

    Ok([Bitmap::parse(first)?, Bitmap::parse(second)?])
  }

  pub(crate) fn points(self) -> u32 {
    match self {
      Self::Dart => 10,
      Self::Orb => 30,
      Self::Spinner => 20,
    }
  }

  pub(crate) fn row(row: i16) -> Self {
    match row {
      0 => Self::Orb,
      1 => Self::Spinner,
      _ => Self::Dart,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn frames() {
    for kind in [Kind::Dart, Kind::Orb, Kind::Spinner] {
      assert_eq!(
        kind.frames().unwrap().map(|frame| frame.size()),
        [Drone::SIZE, Drone::SIZE],
      );
    }
  }

  #[test]
  fn row() {
    #[track_caller]
    fn case(row: i16, expected: (Kind, u32)) {
      let kind = Kind::row(row);
      assert_eq!((kind, kind.points()), expected);
    }

    case(0, (Kind::Orb, 30));
    case(1, (Kind::Spinner, 20));
    case(2, (Kind::Dart, 10));
    case(3, (Kind::Dart, 10));
  }
}
