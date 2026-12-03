use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  pub(crate) dog: [Handle<Image>; 2],
  ewe: [Handle<Image>; 2],
  goat: [Handle<Image>; 2],
  pub(crate) ring: [Handle<Image>; 3],
  sulk: Handle<Image>,
  pub(crate) wolf: [Handle<Image>; 2],
}

impl Skin {
  const LEGS: [&str; 2] = [
    "
    ..3....3....
    ..3....3....
    ",
    "
    .3......3...
    3........3..
    ",
  ];

  pub(crate) fn dog() -> Result<[Bitmap; 2]> {
    Self::walk(
      "
      .........77..
      7.......7888.
      87......88085
      .888888888855
      .8888888888..
      .8855555588..
      ",
      [
        "
        .8.8....8.8..
        .8.8....8.8..
        ",
        "
        8..8....8..8.
        8...8..8...8.
        ",
      ],
    )
  }

  pub(crate) fn ewe() -> Result<[Bitmap; 2]> {
    Self::walk(
      "
      ..5555555...
      .555555555..
      55555555533.
      555555555353
      455555555333
      .4455555543.
      ..444444....
      ",
      Self::LEGS,
    )
  }

  pub(crate) fn frames(&self, kind: Kind, mood: Mood) -> [Handle<Image>; 2] {
    match (kind, mood) {
      (Kind::Ewe, Mood::Sulking) => [self.sulk.clone(), self.sulk.clone()],
      (Kind::Ewe, _) => self.ewe.clone(),
      (Kind::Goat, _) => self.goat.clone(),
    }
  }

  pub(crate) fn goat() -> Result<[Bitmap; 2]> {
    Self::walk(
      "
      .........5.5
      ..4444444444
      .44444444404
      444444444444
      34444444444.
      .33444443.5.
      ..333333....
      ",
      Self::LEGS,
    )
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    Ok(Self {
      dog: Self::dog()?.map(|frame| images.add(frame.image())),
      ewe: Self::ewe()?.map(|frame| images.add(frame.image())),
      goat: Self::goat()?.map(|frame| images.add(frame.image())),
      ring: Self::ring().map(|frame| images.add(frame.image())),
      sulk: images.add(Self::sulk()?.image()),
      wolf: Self::wolf()?.map(|frame| images.add(frame.image())),
    })
  }

  fn ring() -> [Bitmap; 3] {
    [18, 36, 54].map(|radius| {
      let mut bitmap = Bitmap::new(111, 111);
      bitmap.ring(I16Vec2::ZERO, radius, Ink::Bone);
      bitmap
    })
  }

  pub(crate) fn sulk() -> Result<Bitmap> {
    Bitmap::parse(
      "
      .........6.6
      ..5555555.6.
      .555555555..
      55555555533.
      555555555333
      455555555303
      445555555433
      .4444444443.
      ............
      ",
    )
  }

  fn walk(body: &str, legs: [&str; 2]) -> Result<[Bitmap; 2]> {
    let [stand, stride] = legs;

    Ok([
      Bitmap::parse(&format!("{body}{stand}"))?,
      Bitmap::parse(&format!("{body}{stride}"))?,
    ])
  }

  pub(crate) fn wolf() -> Result<[Bitmap; 2]> {
    Self::walk(
      "
      ..........d.d.
      d.........ddd.
      dd........d6dd
      .dddddddddddd5
      .ddddddddddd..
      ..dddddddddd..
      ..2dddddddd2..
      ",
      [
        "
        ..2.2....2.2..
        ..2.2....2.2..
        ",
        "
        .2.2......2.2.
        2...2....2...2
        ",
      ],
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn frames() {
    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images).unwrap();

    assert_eq!(
      (
        images.len(),
        skin.frames(Kind::Ewe, Mood::Grazing) == skin.ewe,
        skin.frames(Kind::Ewe, Mood::Sulking)
          == [skin.sulk.clone(), skin.sulk.clone()],
        skin.frames(Kind::Goat, Mood::Sulking) == skin.goat,
      ),
      (12, true, true, true),
    );
  }

  #[test]
  fn sizes() {
    #[track_caller]
    fn case(frames: &[Bitmap], expected: (f32, f32)) {
      for frame in frames {
        assert_eq!(frame.size(), Vec2::new(expected.0, expected.1));
      }
    }

    case(&Skin::dog().unwrap(), (13.0, 8.0));
    case(&Skin::ewe().unwrap(), (12.0, 9.0));
    case(&Skin::goat().unwrap(), (12.0, 9.0));
    case(&Skin::ring(), (111.0, 111.0));
    case(&[Skin::sulk().unwrap()], (12.0, 9.0));
    case(&Skin::wolf().unwrap(), (14.0, 9.0));
  }
}
