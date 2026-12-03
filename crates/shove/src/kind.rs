use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Kind {
  Crab,
  Turtle,
}

impl Kind {
  pub(crate) fn frames(self) -> Result<[Bitmap; 2]> {
    let frames = match self {
      Self::Crab => [
        "
        c.c..........c.c
        ccc..50..05..ccc
        .c...c....c...c.
        .c.cccccccccc.c.
        .ccccbbbbbbcccc.
        ..cccccccccccc..
        ..ccccc00ccccc..
        ..cccccccccccc..
        .c.cccccccccc.c.
        c..c.c....c.c..c
        ",
        "
        .c............c.
        ccc..50..05..ccc
        .c...c....c...c.
        .c.cccccccccc.c.
        .ccccbbbbbbcccc.
        ..cccccccccccc..
        ..ccccc00ccccc..
        ..cccccccccccc..
        c..cccccccccc..c
        .c.c..c..c..c.c.
        ",
      ],
      Self::Turtle => [
        "
        ....dddddddd....
        ..dddeeddeeddd..
        .ddddeeddeedddd.
        .dddddddddddddd.
        ddeeddddddddeedd
        dddddddddddddddd
        2222222222222222
        .aa.aaaaaaaa.aa.
        .aa.a50aa05a.aa.
        ....aaaaaaaa....
        .....aaaaaa.....
        ",
        "
        ....dddddddd....
        ..dddeeddeeddd..
        .ddddeeddeedddd.
        .dddddddddddddd.
        ddeeddddddddeedd
        dddddddddddddddd
        2222222222222222
        aa..aaaaaaaa..aa
        aa..a50aa05a..aa
        ....aaaaaaaa....
        .....aaaaaa.....
        ",
      ],
    };

    let [first, second] = frames;

    Ok([Bitmap::parse(first)?, Bitmap::parse(second)?])
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn frames() {
    #[track_caller]
    fn case(kind: Kind, expected: (u16, u16)) {
      assert_eq!(
        kind
          .frames()
          .unwrap()
          .map(|frame| (frame.width(), frame.height())),
        [expected, expected],
      );
    }

    case(Kind::Crab, (16, 10));
    case(Kind::Turtle, (16, 11));
  }
}
