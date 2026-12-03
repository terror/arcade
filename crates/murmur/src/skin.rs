use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  pub(crate) hawk: [Handle<Image>; 2],
  pub(crate) leader: [Handle<Image>; 2],
  pub(crate) omen: Handle<Image>,
  pub(crate) starling: [Handle<Image>; 2],
  pub(crate) stray: [Handle<Image>; 2],
}

impl Skin {
  fn frames(
    images: &mut Assets<Image>,
    frames: [Bitmap; 2],
  ) -> [Handle<Image>; 2] {
    frames.map(|frame| images.add(frame.image()))
  }

  pub(crate) fn hawk() -> Result<[Bitmap; 2]> {
    Ok([
      Bitmap::parse(
        "
        ....77..........
        ....777.........
        .....7777.......
        f....f7777.555..
        ffffffffff55058.
        .fffffffff5558..
        ...ffffff.......
        ................
        ................
        ",
      )?,
      Bitmap::parse(
        "
        ................
        ................
        ................
        f.........555...
        ffffffffff55058.
        .fff7777ff5558..
        ....7777f.......
        ....777.........
        ....77..........
        ",
      )?,
    ])
  }

  pub(crate) fn leader() -> Result<[Bitmap; 2]> {
    Ok([
      Bitmap::parse(
        "
        ..55....
        ..855...
        88888807
        .888888.
        ..8888..
        ........
        ",
      )?,
      Bitmap::parse(
        "
        ........
        88888807
        .888888.
        ..8558..
        ..855...
        ..55....
        ",
      )?,
    ])
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    Ok(Self {
      hawk: Self::frames(images, Self::hawk()?),
      leader: Self::frames(images, Self::leader()?),
      omen: images.add(Self::omen()?.image()),
      starling: Self::frames(images, Self::starling()?),
      stray: Self::frames(images, Self::stray()?),
    })
  }

  pub(crate) fn omen() -> Result<Bitmap> {
    let mut bitmap = Bitmap::new(9, 11);
    bitmap.fill(0, 0, 9, 11, Ink::Cherry);
    bitmap.fill(1, 1, 7, 9, Ink::Void);
    bitmap.stamp(&Bitmap::text("!", Ink::Gold)?, 0, 0);
    Ok(bitmap)
  }

  pub(crate) fn starling() -> Result<[Bitmap; 2]> {
    Ok([
      Bitmap::parse(
        "
        .00...
        .a00..
        000058
        .000..
        ......
        ",
      )?,
      Bitmap::parse(
        "
        ......
        000058
        .a00..
        .00...
        .0....
        ",
      )?,
    ])
  }

  pub(crate) fn stray() -> Result<[Bitmap; 2]> {
    Ok([
      Bitmap::parse(
        "
        .55...
        .455..
        555508
        .555..
        ......
        ",
      )?,
      Bitmap::parse(
        "
        ......
        555508
        .455..
        .55...
        .5....
        ",
      )?,
    ])
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    let mut images = Assets::<Image>::default();

    Skin::new(&mut images).unwrap();

    assert_eq!(
      (
        images.len(),
        Skin::hawk().unwrap().map(|frame| frame.size()),
        Skin::leader().unwrap().map(|frame| frame.size()),
        Skin::omen().unwrap().size(),
        Skin::starling().unwrap().map(|frame| frame.size()),
        Skin::stray().unwrap().map(|frame| frame.size()),
      ),
      (
        9,
        [Vec2::new(16.0, 9.0); 2],
        [Vec2::new(8.0, 6.0); 2],
        Vec2::new(9.0, 11.0),
        [Vec2::new(6.0, 5.0); 2],
        [Vec2::new(6.0, 5.0); 2],
      ),
    );
  }
}
