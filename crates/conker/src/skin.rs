use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  husk: [Handle<Image>; 2],
  pub(crate) kid: [Handle<Image>; 2],
  wasp: [Handle<Image>; 2],
}

impl Skin {
  pub(crate) fn frames(&self, kind: Kind) -> Vec<Handle<Image>> {
    match kind {
      Kind::Husk => self.husk.to_vec(),
      Kind::Wasp => self.wasp.to_vec(),
    }
  }

  pub(crate) fn kid() -> Result<[Bitmap; 2]> {
    Ok([
      Bitmap::parse(
        "
        ...6666...
        ..666666..
        .66666666.
        ..555555..
        ..505505..
        ..555555..
        .cccccccc.
        5cccccccc5
        .cccccccc.
        ..33..33..
        ..44..44..
        ..44......
        ",
      )?,
      Bitmap::parse(
        "
        ...6666...
        ..666666..
        .66666666.
        ..555555..
        ..505505..
        ..555555..
        .cccccccc.
        5cccccccc5
        .cccccccc.
        ..33..33..
        ..44..44..
        ......44..
        ",
      )?,
    ])
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    let mut load =
      |frames: [Bitmap; 2]| frames.map(|frame| images.add(frame.image()));

    Ok(Self {
      husk: load(Kind::Husk.frames()?),
      kid: load(Self::kid()?),
      wasp: load(Kind::Wasp.frames()?),
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images).unwrap();

    assert_eq!(
      (
        images.len(),
        Skin::kid().unwrap().map(|frame| frame.size()),
        skin.frames(Kind::Husk) == skin.husk,
        skin.frames(Kind::Wasp) == skin.wasp,
      ),
      (6, [Vec2::new(10.0, 12.0); 2], true, true),
    );
  }
}
