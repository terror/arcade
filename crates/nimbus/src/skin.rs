use super::*;

#[derive(Resource)]
pub(crate) struct Skin {
  cactus: [Bitmap; 2],
  calm: [Bitmap; 2],
  mush: Bitmap,
  smug: [Bitmap; 2],
  stages: [Bitmap; 5],
  pub(crate) sun: [Bitmap; 2],
  twig: Bitmap,
  wilted: Bitmap,
  worried: [Bitmap; 2],
  wrung: [Bitmap; 2],
}

impl Skin {
  const BUD: &str = "
    ......ee......
    .....eeee.....
    .....eeee.....
    .....aeea.....
    ......aa......
    .99...aa......
    9999..aa..99..
    99999.aa.9999.
    .9999aaa99999.
    ...99aaa999...
    ......aa......
    .99...aa..99..
    9999..aa.9999.
    .9999aaa9999..
    ......aa......
    ....ffffff....
    ..ffffffffff..
    ";

  const BUSY: &str = "
    .0......0.
    0.0....0.0
    ..........
    ....00....
    ....00....
    ";

  const CACTUS: &str = "
    ......ee......
    .....eeee.....
    ....9aaaaa....
    ...9aaaaaaa...
    ...9aaaaaaa...
    .a.9aaaaaaa...
    .a.9aaaaaaa.a.
    .a.9aaa00aa.a.
    .aaaaaaaaaa.a.
    ..a9aaaaaaaaa.
    ...9aaaaaaaa..
    ...9aaaaaaa...
    ...9aaaaaaa...
    ...9aaaaaaa...
    ";

  const CALM: &str = "
    .00....00.
    .00....00.
    ..........
    ...0..0...
    ....00....
    ";

  const FLOWER: &str = "
    ....ee..ee....
    ...eeeeeeee...
    ..eeee88eeee..
    .eeee8888eeee.
    .eeee8888eeee.
    ..eeee88eeee..
    ...eeeeeeee...
    ....ee..ee....
    ......aa......
    .99...aa......
    9999..aa..99..
    99999.aa.9999.
    .9999aaa99999.
    ...99aaa999...
    ......aa......
    .99...aa..99..
    9999..aa.9999.
    .9999aaa9999..
    ......aa......
    ....ffffff....
    ..ffffffffff..
    ";

  const GAUGE: u16 = 24;

  pub(crate) const HEIGHT: u16 = 54;

  const LEAFY: &str = "
    ......99......
    .....9999.....
    .....9999.....
    ......aa......
    .99...aa......
    9999..aa..99..
    99999.aa.9999.
    .9999aaa99999.
    ...99aaa999...
    ......aa......
    ......aa......
    ......aa......
    ....ffffff....
    ..ffffffffff..
    ";

  const LIMP: &str = "
    .......44444............
    ....44444444444.4444....
    ..444444444444444444444.
    .44344444444444444443444
    444434444444444444434444
    443444444444444444443444
    444444444444444444444444
    344444444444444444444443
    .3344444444444444444433.
    ...333333333333333333...
    ";

  const PLAIN: &str = "
    .........5555...............
    .......55555555...5555......
    ....555555555555555555555...
    ..5555555555555555555555555.
    .555555555555555555555555555
    5555555555555555555555555555
    5555555555555555555555555555
    5555555555555555555555555555
    5555555555555555555555555555
    4555555555555555555555555554
    .44555555555555555555555544.
    ...4444444444444444444444...
    ";

  const PUFFY: &str = "
    ..........5555..................
    ........55555555....55555.......
    .......5555555555.555555555.....
    ....5555555555555555555555555...
    ..55555555555555555555555555555.
    .5555555555555555555555555555555
    55555555555555555555555555555555
    55555555555555555555555555555555
    55555555555555555555555555555555
    55555555555555555555555555555555
    45555555555555555555555555555554
    .445555555555555555555555555544.
    ..4444444444444444444444444444..
    ";

  const RIM: u16 = 40;

  const SEED: &str = "
    ....9.....
    ...ffff...
    .ffffffff.
    ";

  const SMUG: &str = "
    .000....000.
    ..00....00..
    ee........ee
    ....0..0....
    .....00.....
    ";

  const SPENT: &str = "
    0.0....0.0
    .0......0.
    0.0....0.0
    ..........
    ...0000...
    ..0....0..
    ";

  const SPROUT: &str = "
    .99....99.
    9999..9999
    .999aa999.
    ....aa....
    ....aa....
    ....aa....
    ...ffff...
    .ffffffff.
    ";

  const SUN: [&str; 2] = [
    "
    .......8.......
    .......8.......
    ...............
    .....88888.....
    ....8888888....
    ...888888888...
    ...880888088...
    88.888888888.88
    ...808888808...
    ...880000087...
    ....8888877....
    .....88777.....
    ...............
    .......8.......
    .......8.......
    ",
    "
    ...............
    .8...........8.
    ..8.........8..
    .....88888.....
    ....8888888....
    ...888888888...
    ...880888088...
    ...888888888...
    ...808888808...
    ...880000087...
    ....8888877....
    .....88777.....
    ..8.........8..
    .8...........8.
    ...............
    ",
  ];

  pub(crate) const WIDTH: u16 = 40;

  const WILTED: &str = "
    ......aaaa....
    .....aa..aa...
    .....a....a...
    .....a...888..
    .....a...888..
    .....a....8...
    .....a........
    ....ffffff....
    ..ffffffffff..
    ";

  const WORRIED: &str = "
    ..0....0.b
    .0......0b
    .00....00.
    .00....00.
    ..........
    ...0000...
    ";

  pub(crate) fn cloud(&self, mood: Mood, busy: bool) -> &Bitmap {
    let frames = match mood {
      Mood::Calm => &self.calm,
      Mood::Smug => &self.smug,
      Mood::Worried => &self.worried,
      Mood::Wrung => &self.wrung,
    };

    &frames[usize::from(busy)]
  }

  fn faces(body: &str, chin: u16, face: &str) -> Result<[Bitmap; 2]> {
    let body = Bitmap::parse(body)?;

    let mut frames = [body.clone(), body];

    for (frame, face) in frames.iter_mut().zip([face, Self::BUSY]) {
      Self::put(frame, &Bitmap::parse(face)?, chin);
    }

    Ok(frames)
  }

  fn husk(art: &Bitmap) -> Bitmap {
    let mut husk = Bitmap::new(art.width(), art.height());

    for (x, y, _) in art.pixels() {
      husk.fill(x, y, 1, 1, Ink::Slate);
    }

    husk
  }

  pub(crate) fn new() -> Result<Self> {
    let cactus = Bitmap::parse(Self::CACTUS)?;

    let wilted = Bitmap::parse(Self::WILTED)?;

    let eyes = |top: u16, height: u16| {
      let mut bitmap = cactus.clone();

      for left in [5, 9] {
        bitmap.fill(left, top, 1, height, Ink::Void);
      }

      bitmap
    };

    let [high, low] = Self::SUN;

    Ok(Self {
      cactus: [eyes(5, 2), eyes(6, 1)],
      calm: Self::faces(Self::PLAIN, 10, Self::CALM)?,
      mush: Self::husk(&cactus),
      smug: Self::faces(Self::PUFFY, 10, Self::SMUG)?,
      stages: [
        Bitmap::parse(Self::SEED)?,
        Bitmap::parse(Self::SPROUT)?,
        Bitmap::parse(Self::LEAFY)?,
        Bitmap::parse(Self::BUD)?,
        Bitmap::parse(Self::FLOWER)?,
      ],
      sun: [Bitmap::parse(high)?, Bitmap::parse(low)?],
      twig: Self::husk(&wilted),
      wilted,
      worried: Self::faces(Self::PLAIN, 10, Self::WORRIED)?,
      wrung: Self::faces(Self::LIMP, 9, Self::SPENT)?,
    })
  }

  pub(crate) fn planter(
    &self,
    planter: Planter,
    blink: bool,
    flash: bool,
  ) -> Bitmap {
    let (plant, pot, gauge) = match (planter.alive, planter.kind) {
      (false, Kind::Cactus) => (&self.mush, Ink::Slate, Ink::Void),
      (false, Kind::Flower) => (&self.twig, Ink::Slate, Ink::Void),
      (true, Kind::Cactus) => {
        (&self.cactus[usize::from(blink)], Ink::Violet, Ink::Cherry)
      }
      (true, Kind::Flower) if planter.parched() => {
        (&self.wilted, Ink::Ember, Ink::Void)
      }
      (true, Kind::Flower) if planter.moisture < Planter::MOIST => {
        (&self.stages[planter.stage()], Ink::Ember, Ink::Azure)
      }
      (true, Kind::Flower) => {
        (&self.stages[planter.stage()], Ink::Ember, Ink::Aqua)
      }
    };

    let mut bitmap = Bitmap::new(Self::WIDTH, Self::HEIGHT);

    Self::put(&mut bitmap, &Self::pot(pot), Self::HEIGHT);
    Self::put(&mut bitmap, plant, Self::RIM);

    if planter.alive && planter.parched() && flash {
      bitmap.fill(7, 45, Self::GAUGE + 2, 5, Ink::Cherry);
      bitmap.fill(8, 46, Self::GAUGE, 3, Ink::Void);
    }

    for column in 0..Self::GAUGE {
      let level = f32::from(column) * Planter::FULL / f32::from(Self::GAUGE);

      if planter.alive && level < planter.moisture {
        bitmap.fill(8 + column, 46, 1, 3, gauge);
      }
    }

    bitmap
  }

  fn pot(ink: Ink) -> Bitmap {
    let (light, dark) = ink.shades();

    let mut bitmap = Bitmap::new(32, 14);

    bitmap.fill(0, 0, 32, 3, ink);
    bitmap.fill(0, 0, 32, 1, light);
    bitmap.fill(1, 3, 30, 7, ink);
    bitmap.fill(1, 3, 30, 1, dark);
    bitmap.fill(2, 10, 28, 2, ink);
    bitmap.fill(3, 12, 26, 2, ink);
    bitmap.fill(3, 13, 26, 1, dark);
    bitmap.fill(3, 5, Self::GAUGE + 2, 5, Ink::Void);

    bitmap
  }

  fn put(target: &mut Bitmap, art: &Bitmap, bottom: u16) {
    let [middle, half, top] = [
      target.height() / 2,
      art.height() / 2,
      bottom.saturating_sub(art.height()),
    ]
    .map(|rows| i16::try_from(rows).unwrap_or_default());

    target.stamp(art, 0, middle - half - top);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn cloud() {
    #[track_caller]
    fn case(mood: Mood, expected: (Vec2, bool)) {
      let skin = Skin::new().unwrap();

      assert_eq!(
        (
          skin.cloud(mood, false).size(),
          skin.cloud(mood, false) == skin.cloud(mood, true),
        ),
        expected,
      );
    }

    case(Mood::Calm, (Vec2::new(28.0, 12.0), false));
    case(Mood::Smug, (Vec2::new(32.0, 13.0), false));
    case(Mood::Worried, (Vec2::new(28.0, 12.0), false));
    case(Mood::Wrung, (Vec2::new(24.0, 10.0), false));
  }

  #[test]
  fn planter() {
    #[track_caller]
    fn case(planter: Planter, flash: bool, expected: (Vec2, [usize; 4])) {
      let bitmap = Skin::new().unwrap().planter(planter, false, flash);

      let count = |ink: Ink| {
        bitmap
          .pixels()
          .filter(|(_, _, pixel)| *pixel == ink)
          .count()
      };

      assert_eq!(
        (
          bitmap.size(),
          [Ink::Aqua, Ink::Azure, Ink::Cherry, Ink::Slate].map(count),
        ),
        expected,
      );
    }

    let size = Vec2::new(40.0, 54.0);

    case(Planter::default(), false, (size, [36, 0, 56, 0]));

    case(
      Planter {
        moisture: 20.0,
        ..default()
      },
      false,
      (size, [0, 15, 56, 0]),
    );

    case(
      Planter {
        moisture: 0.0,
        ..default()
      },
      true,
      (size, [0, 0, 114, 0]),
    );

    case(
      Planter {
        moisture: 50.0,
        ..Planter::cactus()
      },
      false,
      (size, [0, 0, 36, 0]),
    );

    case(
      Planter {
        alive: false,
        ..default()
      },
      false,
      (size, [0, 0, 0, 233]),
    );
  }
}
