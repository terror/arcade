use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  balls: HashMap<Ink, Handle<Image>>,
  bumpers: HashMap<Lean, Handle<Image>>,
  faces: HashMap<(Face, Ink), Handle<Image>>,
  pub(crate) funnel: Handle<Image>,
  paddles: HashMap<Paddle, Handle<Image>>,
}

impl Skin {
  pub(crate) fn ball(&self, ink: Ink) -> Handle<Image> {
    self.balls.get(&ink).cloned().unwrap_or_default()
  }

  pub(crate) fn bumper(&self, lean: Lean) -> Handle<Image> {
    self.bumpers.get(&lean).cloned().unwrap_or_default()
  }

  pub(crate) fn face(&self, face: Face, ink: Ink) -> Handle<Image> {
    self.faces.get(&(face, ink)).cloned().unwrap_or_default()
  }

  pub(crate) fn funnel() -> Result<Bitmap> {
    Bitmap::parse(
      "
      44444444444444444444
      43333333333333333334
      .433300000000003334.
      .433000000000000334.
      .433000000000000334.
      .433000000000000334.
      .433000000000000334.
      .433000000000000334.
      ..4330000000000334..
      ..4333000000003334..
      ...43330000003334...
      ....433300003334....
      .....4333003334.....
      ......43300334......
      ",
    )
  }

  pub(crate) fn gumball(ink: Ink) -> Result<Bitmap> {
    Self::tint(
      "
      ..mmmm..
      .mhhmmm.
      mhhmmmmm
      mhmmmmmm
      mmmmmmms
      mmmmmmss
      .mmmmss.
      ..ssss..
      ",
      ink,
    )
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    let mut balls = HashMap::new();

    let mut faces = HashMap::new();

    for ink in Cup::INKS {
      balls.insert(ink, images.add(Self::gumball(ink)?.image()));

      for face in Face::ALL {
        faces.insert((face, ink), images.add(face.bitmap(ink)?.image()));
      }
    }

    Ok(Self {
      balls,
      bumpers: Lean::ALL
        .into_iter()
        .map(|lean| (lean, images.add(Paddle::beam(lean, Ink::Slate).image())))
        .collect(),
      faces,
      funnel: images.add(Self::funnel()?.image()),
      paddles: Paddle::all()
        .map(|paddle| (paddle, images.add(paddle.bitmap().image())))
        .collect(),
    })
  }

  pub(crate) fn paddle(&self, paddle: Paddle) -> Handle<Image> {
    self.paddles.get(&paddle).cloned().unwrap_or_default()
  }

  pub(crate) fn tint(art: &str, ink: Ink) -> Result<Bitmap> {
    let (light, dark) = ink.shades();

    let symbol = |ink: Ink| {
      Ink::ALL
        .iter()
        .position(|other| *other == ink)
        .and_then(|index| u32::try_from(index).ok())
        .and_then(|index| char::from_digit(index, 16))
        .unwrap_or('.')
    };

    Bitmap::parse(
      &art
        .chars()
        .map(|character| match character {
          'h' => symbol(light),
          'm' => symbol(ink),
          's' => symbol(dark),
          _ => character,
        })
        .collect::<String>(),
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images).unwrap();

    let blank = Handle::default();

    assert_eq!(
      (
        images.len(),
        Skin::funnel().unwrap().size(),
        skin.ball(Ink::Aqua) == blank,
        skin.ball(Ink::Void) == blank,
        skin.bumper(Lean::Left) == blank,
        skin.face(Face::Burp, Ink::Gold) == blank,
        skin.paddle(Paddle {
          lean: Lean::Right,
          temper: Temper::Stirring,
        }) == blank,
      ),
      (24, Vec2::new(20.0, 14.0), false, true, false, false, false),
    );
  }

  #[test]
  fn tint() {
    assert_eq!(
      Skin::tint("hms.", Ink::Cherry).unwrap(),
      Bitmap::parse("e6f.").unwrap(),
    );
  }
}
