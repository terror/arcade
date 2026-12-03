use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Kind {
  Cake,
  Cat,
  Plate,
  Teapot,
}

impl Kind {
  const GRAVITY: f32 = 90.0;

  const PEAK: f32 = 8.0;

  const RICHNESS: f32 = 0.35;

  const WEIGHT: f32 = 15.0;

  pub(crate) fn frames(self) -> Result<Vec<Bitmap>> {
    let frames = match self {
      Self::Cake => vec![
        "
        ......8.......
        ......5.......
        ..eeeeeeeeee..
        .eeeeeeeeeeee.
        .e5ee5ee5ee5e.
        .ffffffffffff.
        .555555555555.
        .ffffffffffff.
        44444444444444
        ",
        "
        .......7......
        ......5.......
        ..eeeeeeeeee..
        .eeeeeeeeeeee.
        .e5ee5ee5ee5e.
        .ffffffffffff.
        .555555555555.
        .ffffffffffff.
        44444444444444
        ",
      ],
      Self::Cat => vec![
        "
        .7...7........
        .77.77......7.
        .77777.....77.
        .70707.....7..
        .77677....77..
        .777777777777.
        .77777777777..
        .77777777777..
        .55..55.55.55.
        ",
        "
        .7...7........
        .77.77........
        .77777......7.
        .7f7f7.....77.
        .77677....77..
        .777777777777.
        .77777777777..
        .77777777777..
        .55..55.55.55.
        ",
      ],
      Self::Plate => vec![
        "
        5555555555555555
        .45555555555554.
        ...4444444444...
        .....444444.....
        ",
      ],
      Self::Teapot => vec![
        "
        ......55......
        ....bbbbbb....
        b..bbbbbbbb.bb
        bb.b5bbbbbbb.b
        .bbb5bbbbbbb.b
        ..bbbbbbbbbbbb
        ...bbbbbbbb...
        ....cccccc....
        ",
      ],
    };

    frames.iter().map(|frame| Bitmap::parse(frame)).collect()
  }

  pub(crate) fn grade(roll: f32, level: f32) -> Self {
    let grade = roll * (1.0 + Self::RICHNESS * level.min(Self::PEAK));

    if grade < 1.0 {
      Self::Plate
    } else if grade < 1.6 {
      Self::Teapot
    } else if grade < 2.2 {
      Self::Cake
    } else {
      Self::Cat
    }
  }

  pub(crate) fn gravity(self) -> f32 {
    Self::GRAVITY + Self::WEIGHT * (self.heft() - 1.0)
  }

  pub(crate) fn heft(self) -> f32 {
    match self {
      Self::Cake => 3.0,
      Self::Cat => 4.0,
      Self::Plate => 1.0,
      Self::Teapot => 2.0,
    }
  }

  pub(crate) fn height(self) -> f32 {
    match self {
      Self::Cake | Self::Cat => 9.0,
      Self::Plate => 3.0,
      Self::Teapot => 8.0,
    }
  }

  pub(crate) fn ink(self) -> Ink {
    match self {
      Self::Cake => Ink::Orchid,
      Self::Cat => Ink::Ember,
      Self::Plate => Ink::Bone,
      Self::Teapot => Ink::Aqua,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn frames() {
    #[track_caller]
    fn case(kind: Kind, expected: &[Vec2]) {
      assert_eq!(
        kind
          .frames()
          .unwrap()
          .iter()
          .map(Bitmap::size)
          .collect::<Vec<Vec2>>(),
        expected,
      );
    }

    case(Kind::Cake, &[Vec2::new(14.0, 9.0), Vec2::new(14.0, 9.0)]);
    case(Kind::Cat, &[Vec2::new(14.0, 9.0), Vec2::new(14.0, 9.0)]);
    case(Kind::Plate, &[Vec2::new(16.0, 4.0)]);
    case(Kind::Teapot, &[Vec2::new(14.0, 8.0)]);
  }

  #[test]
  fn grade() {
    #[track_caller]
    fn case(roll: f32, level: f32, expected: (Kind, f32, f32, f32, Ink)) {
      let kind = Kind::grade(roll, level);

      assert_eq!(
        (kind, kind.gravity(), kind.heft(), kind.height(), kind.ink()),
        expected,
      );
    }

    case(0.9, 0.0, (Kind::Plate, 90.0, 1.0, 3.0, Ink::Bone));
    case(0.9, 2.0, (Kind::Teapot, 105.0, 2.0, 8.0, Ink::Aqua));
    case(0.9, 4.0, (Kind::Cake, 120.0, 3.0, 9.0, Ink::Orchid));
    case(0.9, 8.0, (Kind::Cat, 135.0, 4.0, 9.0, Ink::Ember));
    case(0.25, 99.0, (Kind::Plate, 90.0, 1.0, 3.0, Ink::Bone));
  }
}
