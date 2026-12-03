use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin(Vec<(Rocket, Bitmap, Handle<Image>)>);

impl Skin {
  pub(crate) const CROWD: [Ink; 8] = [
    Ink::Cherry,
    Ink::Aqua,
    Ink::Gold,
    Ink::Lime,
    Ink::Orchid,
    Ink::Azure,
    Ink::Ember,
    Ink::Violet,
  ];

  const GILT: [(Ink, Ink); 5] = [
    (Ink::Cherry, Ink::Gold),
    (Ink::Orchid, Ink::Bone),
    (Ink::Wine, Ink::Ember),
    (Ink::Aqua, Ink::Ember),
    (Ink::Azure, Ink::Cherry),
  ];

  pub(crate) fn art(rocket: Rocket) -> Result<Bitmap> {
    let bitmap = match rocket.kind {
      Kind::Dud => return Self::dud(),
      Kind::Fork => Self::fork()?,
      Kind::Plain => Self::plain()?,
      Kind::Starter => Self::dyed(&Self::plain()?, &Self::GILT),
    };

    Ok(Self::turned(&bitmap, rocket.heading))
  }

  pub(crate) fn bitmap(&self, rocket: Rocket) -> Option<&Bitmap> {
    self
      .0
      .iter()
      .find(|(candidate, ..)| *candidate == rocket)
      .map(|(_, bitmap, _)| bitmap)
  }

  pub(crate) fn cursor() -> Bitmap {
    let mut bitmap = Bitmap::new(24, 24);

    for (left, top, width, height) in [
      (0, 0, 6, 2),
      (0, 0, 2, 6),
      (18, 0, 6, 2),
      (22, 0, 2, 6),
      (0, 22, 6, 2),
      (0, 18, 2, 6),
      (18, 22, 6, 2),
      (22, 18, 2, 6),
    ] {
      bitmap.fill(left, top, width, height, Ink::Bone);
    }

    bitmap
  }

  fn dud() -> Result<Bitmap> {
    Bitmap::parse(
      "
      ....333......
      ...33443.....
      ...344433.c..
      ...3333333...
      ...4443.33...
      ...4443..3...
      ...2222..c...
      ...4443......
      .c.4443......
      ...4443...c..
      ..3444433....
      .33444433....
      .33.333.33...
      ccccccccccc..
      .cbcccccbc...
      ",
    )
  }

  fn dyed(bitmap: &Bitmap, swaps: &[(Ink, Ink)]) -> Bitmap {
    let mut dyed = Bitmap::new(bitmap.width(), bitmap.height());

    for (x, y, ink) in bitmap.pixels() {
      let ink = swaps
        .iter()
        .find(|(from, _)| *from == ink)
        .map_or(ink, |(_, to)| *to);

      dyed.fill(x, y, 1, 1, ink);
    }

    dyed
  }

  fn fork() -> Result<Bitmap> {
    Bitmap::parse(
      "
      ....dd..........
      ...dedd.........
      ..dedddd........
      .dedddddd.......
      dddddddddd......
      ...5554.........
      ...5554....d....
      ...5554....dd...
      ...5554....ded..
      ...55555555dded.
      ...55555555ddddd
      ...55555555ddddd
      ...44444444dddd.
      ....33.....ddd..
      .....7.....dd...
      ...........d....
      ",
    )
  }

  pub(crate) fn image(&self, rocket: Rocket) -> Handle<Image> {
    self
      .0
      .iter()
      .find(|(candidate, ..)| *candidate == rocket)
      .map_or_default(|(.., image)| image.clone())
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    let mut rockets = Vec::new();

    for kind in [Kind::Dud, Kind::Fork, Kind::Plain, Kind::Starter] {
      for heading in Direction::ALL {
        let rocket = Rocket { heading, kind };
        let bitmap = Self::art(rocket)?;
        let image = images.add(bitmap.image());
        rockets.push((rocket, bitmap, image));
      }
    }

    Ok(Self(rockets))
  }

  fn plain() -> Result<Bitmap> {
    Bitmap::parse(
      "
      .....6.....
      ....666....
      ...6e666...
      ..66e6666..
      .66e66666f.
      666666666ff
      ...55554...
      ...55554...
      ...bbbbc...
      ...55554...
      ...55554...
      ..6555546..
      .66555546f.
      .66.444.6f.
      ....343....
      .....7.....
      ",
    )
  }

  pub(crate) fn spark() -> Result<[Bitmap; 2]> {
    Ok([
      Bitmap::parse(
        "
        ...8...
        ...8...
        ..858..
        8855588
        ..858..
        ...8...
        ...8...
        ",
      )?,
      Bitmap::parse(
        "
        8.....8
        .8.7.8.
        ..858..
        .75557.
        ..858..
        .8.7.8.
        8.....8
        ",
      )?,
    ])
  }

  pub(crate) fn spectator(ink: Ink) -> Result<[Bitmap; 2]> {
    let frames = [
      Bitmap::parse(
        "
        .55555.
        .50505.
        .55555.
        ..555..
        .ccccc.
        c.ccc.c
        ..ccc..
        ..c.c..
        ",
      )?,
      Bitmap::parse(
        "
        .55555.
        .50505.
        c55555c
        c.555.c
        .ccccc.
        ..ccc..
        ..ccc..
        ..c.c..
        ",
      )?,
    ];

    Ok(frames.map(|frame| Self::dyed(&frame, &[(Ink::Azure, ink)])))
  }

  fn turned(bitmap: &Bitmap, heading: Direction) -> Bitmap {
    let (width, height) = (bitmap.width(), bitmap.height());

    let mut turned = match heading {
      Direction::Down | Direction::Up => Bitmap::new(width, height),
      Direction::Left | Direction::Right => Bitmap::new(height, width),
    };

    for (x, y, ink) in bitmap.pixels() {
      let (x, y) = match heading {
        Direction::Down => (width - 1 - x, height - 1 - y),
        Direction::Left => (y, width - 1 - x),
        Direction::Right => (height - 1 - y, x),
        Direction::Up => (x, y),
      };

      turned.fill(x, y, 1, 1, ink);
    }

    turned
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn dyed() {
    assert_eq!(
      Skin::dyed(
        &Bitmap::parse("65.").unwrap(),
        &[(Ink::Cherry, Ink::Bone), (Ink::Bone, Ink::Gold)],
      ),
      Bitmap::parse("58.").unwrap(),
    );
  }

  #[test]
  fn lookup() {
    #[track_caller]
    fn case(skin: &Skin, kind: Kind, expected: (Option<Vec2>, bool)) {
      let rocket = Rocket {
        heading: Direction::Right,
        kind,
      };

      assert_eq!(
        (
          skin.bitmap(rocket).map(Bitmap::size),
          skin.image(rocket) == Handle::default(),
        ),
        expected,
      );
    }

    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images).unwrap();

    assert_eq!(images.len(), 16);

    case(&skin, Kind::Dud, (Some(Vec2::new(13.0, 15.0)), false));
    case(&skin, Kind::Fork, (Some(Vec2::new(16.0, 16.0)), false));
    case(&skin, Kind::Plain, (Some(Vec2::new(16.0, 11.0)), false));
    case(&skin, Kind::Starter, (Some(Vec2::new(16.0, 11.0)), false));
    case(&Skin::default(), Kind::Plain, (None, true));
  }

  #[test]
  fn sprites() {
    assert_eq!(
      (
        Skin::cursor().pixels().count(),
        Skin::spark().unwrap().map(|frame| frame.size()),
        Skin::spectator(Ink::Gold).unwrap().map(|frame| frame
          .pixels()
          .filter(|pixel| pixel.2 == Ink::Gold)
          .count()),
      ),
      (80, [Vec2::splat(7.0); 2], [15, 17]),
    );
  }

  #[test]
  fn turned() {
    #[track_caller]
    fn case(heading: Direction, expected: &str) {
      assert_eq!(
        Skin::turned(&Bitmap::parse("56.\n...").unwrap(), heading),
        Bitmap::parse(expected).unwrap(),
      );
    }

    case(Direction::Up, "56.\n...");
    case(Direction::Right, ".5\n.6\n..");
    case(Direction::Down, "...\n.65");
    case(Direction::Left, "..\n6.\n5.");
  }
}
