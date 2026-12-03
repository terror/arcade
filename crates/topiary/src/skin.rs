use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  pub(crate) closed: Handle<Image>,
  pub(crate) open: Handle<Image>,
  pub(crate) reticle: Handle<Image>,
  pub(crate) snail: [Handle<Image>; 2],
}

impl Skin {
  pub(crate) fn blades() -> Result<[Bitmap; 2]> {
    Self::frames([
      "
      5.........5
      54.......45
      .54.....45.
      .54.....45.
      ..54...45..
      ..54...45..
      ...54.45...
      ....585....
      ....666....
      ...66.66...
      ..66...66..
      .66.....66.
      .6.6...6.6.
      .666...666.
      ",
      "
      .....5.....
      ....545....
      ....545....
      ....545....
      ....545....
      ....545....
      ....545....
      ....585....
      ....666....
      ...66.66...
      ...6...6...
      ...6...6...
      ...66.66...
      ....6.6....
      ",
    ])
  }

  fn frames(art: [&str; 2]) -> Result<[Bitmap; 2]> {
    let [first, second] = art;
    Ok([Bitmap::parse(first)?, Bitmap::parse(second)?])
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    let [open, closed] = Self::blades()?;

    Ok(Self {
      closed: images.add(closed.image()),
      open: images.add(open.image()),
      reticle: images.add(Self::reticle()?.image()),
      snail: Self::snail()?.map(|frame| images.add(frame.image())),
    })
  }

  pub(crate) fn reticle() -> Result<Bitmap> {
    Bitmap::parse(
      "
      555......555
      5..........5
      5..........5
      ............
      ............
      ............
      ............
      ............
      ............
      5..........5
      5..........5
      555......555
      ",
    )
  }

  pub(crate) fn snail() -> Result<[Bitmap; 2]> {
    Self::frames([
      "
      ............5..8
      ............4..4
      ...7777.....4..4
      ..777777....5555
      .77f77f77...5555
      .7f7ff7f7..5555.
      .7f7f77f7.5555..
      .77ffff77.555...
      ..77777755555...
      .555555555555...
      ",
      "
      ................
      ............5..8
      ...7777.....4..4
      ..777777....5555
      .77f77f77...5555
      .7f7ff7f7..5555.
      .7f7f77f7.5555..
      .77ffff77.555...
      ..7777775555....
      ..5555555555....
      ",
    ])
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
        skin.open == skin.closed,
        Skin::blades().unwrap().map(|frame| frame.size()),
        Skin::reticle().unwrap().size(),
        Skin::snail().unwrap().map(|frame| frame.size()),
      ),
      (
        5,
        false,
        [Vec2::new(11.0, 14.0); 2],
        Vec2::new(12.0, 12.0),
        [Vec2::new(16.0, 10.0); 2],
      ),
    );
  }
}
