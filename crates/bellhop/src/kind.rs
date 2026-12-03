use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Kind {
  Chef,
  Ghost,
  Giant,
  Imp,
  Slime,
  Vampire,
}

impl Kind {
  pub(crate) const ALL: [Self; 6] = [
    Self::Chef,
    Self::Ghost,
    Self::Giant,
    Self::Imp,
    Self::Slime,
    Self::Vampire,
  ];

  const ROSTER: &[Self] = &[
    Self::Imp,
    Self::Imp,
    Self::Ghost,
    Self::Slime,
    Self::Vampire,
    Self::Chef,
    Self::Giant,
  ];

  pub(crate) fn clashes(self, other: Self) -> bool {
    matches!(
      (self, other),
      (Self::Chef, Self::Vampire) | (Self::Vampire, Self::Chef),
    )
  }

  pub(crate) fn frames(self) -> Result<[Bitmap; 2]> {
    let frames = match self {
      Self::Chef => [
        "
        ..555555..
        .55555555.
        .55555555.
        ..444444..
        ..aaaaaa..
        ..a0aa0a..
        ..aa66aa..
        .55555555.
        5555455555
        5555455555
        .55555555.
        ..33..33..
        ",
        "
        .55555555.
        .55555555.
        ..555555..
        ..444444..
        ..aaaaaa..
        ..a0aa0a..
        ..aa66aa..
        .55555555.
        5555455555
        5555455555
        .55555555.
        .33....33.
        ",
      ],
      Self::Ghost => [
        "
        ...5555...
        ..555555..
        .55555555.
        .55055055.
        .55055055.
        .55555555.
        .55500555.
        .55555555.
        .55555554.
        .55555544.
        .55.55.54.
        .5..5...4.
        ",
        "
        ..........
        ...5555...
        ..555555..
        .55555555.
        .55055055.
        .55055055.
        .55555555.
        .55500555.
        .55555554.
        .55555544.
        .5.55.544.
        ....5..4..
        ",
      ],
      Self::Giant => [
        "
        ....cccccccc....
        ...cccccccccc...
        ..cccccccccccc..
        ..ccc555555ccc..
        ..cc55500555cc..
        ..cc55500555cc..
        ..ccc555555ccc..
        .cccccccccccccc.
        cccc00000000cccc
        cccc50505050cccc
        cccccccccccccccc
        cccccccccccccccc
        .cccccccccccccc.
        .cccccccccccccc.
        ..cccc....cccc..
        ..dddd....dddd..
        ",
        "
        ....cccccccc....
        ...cccccccccc...
        ..cccccccccccc..
        ..ccc555555ccc..
        ..cc55550055cc..
        ..cc55550055cc..
        ..ccc555555ccc..
        .cccccccccccccc.
        cccc00000000cccc
        cccc05050505cccc
        cccccccccccccccc
        cccccccccccccccc
        .cccccccccccccc.
        .cccccccccccccc.
        .cccc......cccc.
        .dddd......dddd.
        ",
      ],
      Self::Imp => [
        "
        6........6
        66......66
        .77777777.
        7777777777
        7750775077
        7750775077
        7777777777
        7770000777
        .77777777.
        .77777777.
        ..77..77..
        .ff....ff.
        ",
        "
        6........6
        66......66
        .77777777.
        7777777777
        7705770577
        7705770577
        7777777777
        7777007777
        .77777777.
        .77777777.
        ..77..77..
        ..ff..ff..
        ",
      ],
      Self::Slime => [
        "
        ..........
        ..........
        ...9999...
        ..959999..
        .99999999.
        .99099099.
        .99099099.
        9999999999
        9999009999
        9999999999
        a99999999a
        .aaaaaaaa.
        ",
        "
        ..........
        ..........
        ..........
        ...9999...
        .99599999.
        9999999999
        9909999099
        9909999099
        9999009999
        9999999999
        a99999999a
        aaaaaaaaaa
        ",
      ],
      Self::Vampire => [
        "
        ..ffffff..
        .ffffffff.
        .ff5555ff.
        .f565565f.
        .f555555f.
        ..5f55f5..
        dddd66dddd
        dddddddddd
        dddddddddd
        .dddddddd.
        .dddddddd.
        ..ff..ff..
        ",
        "
        ..ffffff..
        .ffffffff.
        .ff5555ff.
        .f565565f.
        .f555555f.
        ..5f55f5..
        .ddd66ddd.
        dddddddddd
        dddddddddd
        dddddddddd
        dd.dddd.dd
        ..ff..ff..
        ",
      ],
    };

    let [first, second] = frames;

    Ok([Bitmap::parse(first)?, Bitmap::parse(second)?])
  }

  pub(crate) fn pace(self) -> f32 {
    match self {
      Self::Chef | Self::Imp | Self::Vampire => 120.0,
      Self::Ghost => 150.0,
      Self::Giant => 90.0,
      Self::Slime => 48.0,
    }
  }

  pub(crate) fn patience(self) -> f32 {
    match self {
      Self::Chef | Self::Vampire => 20.0,
      Self::Ghost => 9.0,
      Self::Giant => 26.0,
      Self::Imp => 24.0,
      Self::Slime => 22.0,
    }
  }

  pub(crate) fn pool(arrived: u32) -> &'static [Self] {
    let count = match arrived {
      0..=5 => 2,
      6..=9 => 3,
      10..=13 => 4,
      14..=19 => 6,
      _ => 7,
    };

    &Self::ROSTER[..count]
  }

  pub(crate) fn size(self) -> Vec2 {
    match self {
      Self::Giant => Vec2::splat(16.0),
      _ => Vec2::new(10.0, 12.0),
    }
  }

  pub(crate) fn tip(self) -> u32 {
    match self {
      Self::Chef | Self::Slime | Self::Vampire => 15,
      Self::Ghost => 20,
      Self::Giant => 30,
      Self::Imp => 10,
    }
  }

  pub(crate) fn weight(self) -> u8 {
    match self {
      Self::Giant => Lift::SEATS,
      _ => 1,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn clashes() {
    #[track_caller]
    fn case(kind: Kind, other: Kind, expected: bool) {
      assert_eq!(kind.clashes(other), expected);
    }

    case(Kind::Chef, Kind::Vampire, true);
    case(Kind::Vampire, Kind::Chef, true);
    case(Kind::Vampire, Kind::Vampire, false);
    case(Kind::Chef, Kind::Imp, false);
  }

  #[test]
  fn frames() {
    for kind in Kind::ALL {
      assert_eq!(
        kind.frames().unwrap().map(|frame| frame.size()),
        [kind.size(), kind.size()],
      );
    }
  }

  #[test]
  fn pool() {
    #[track_caller]
    fn case(arrived: u32, expected: (usize, Option<Kind>)) {
      let pool = Kind::pool(arrived);
      assert_eq!((pool.len(), pool.last().copied()), expected);
    }

    case(2, (2, Some(Kind::Imp)));
    case(6, (3, Some(Kind::Ghost)));
    case(10, (4, Some(Kind::Slime)));
    case(14, (6, Some(Kind::Chef)));
    case(20, (7, Some(Kind::Giant)));
  }

  #[test]
  fn traits() {
    assert_eq!(
      Kind::ALL.map(|kind| {
        (kind.pace(), kind.patience(), kind.tip(), kind.weight())
      }),
      [
        (120.0, 20.0, 15, 1),
        (150.0, 9.0, 20, 1),
        (90.0, 26.0, 30, 3),
        (120.0, 24.0, 10, 1),
        (48.0, 22.0, 15, 1),
        (120.0, 20.0, 15, 1),
      ],
    );
  }
}
