use super::*;

#[derive(Resource)]
pub(crate) struct Skin {
  pub(crate) fish: [Handle<Image>; 2],
  pub(crate) orca: [Handle<Image>; 2],
  pub(crate) penguin: [Handle<Image>; 2],
  pub(crate) slide: Handle<Image>,
}

impl Skin {
  pub(crate) fn fish() -> Result<[Bitmap; 2]> {
    Self::frames([
      "
      7...7777..
      77.7777077
      7777777777
      7778888877
      77.888877.
      7...7777..
      ",
      "
      ....7777..
      .7.7777077
      .777777777
      .778888877
      .7.888877.
      ....7777..
      ",
    ])
  }

  fn frames(art: [&str; 2]) -> Result<[Bitmap; 2]> {
    let [first, second] = art;
    Ok([Bitmap::parse(first)?, Bitmap::parse(second)?])
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    let mut load =
      |frames: [Bitmap; 2]| frames.map(|frame| images.add(frame.image()));

    Ok(Self {
      fish: load(Self::fish()?),
      orca: load(Self::orca()?),
      penguin: load(Self::penguin()?),
      slide: images.add(Self::slide()?.image()),
    })
  }

  pub(crate) fn orca() -> Result<[Bitmap; 2]> {
    Self::frames([
      "
      ....00....
      ...000....
      ...0300...
      ..00300...
      ..003000..
      .0003000..
      .00000000.
      5b5bb5b5b5
      .b..b..b..
      ",
      "
      ....00....
      ...000....
      ...0300...
      ..00300...
      ..003000..
      .0003000..
      .00000000.
      b5b55b5b5b
      ..b..b..b.
      ",
    ])
  }

  pub(crate) fn penguin() -> Result<[Bitmap; 2]> {
    Self::frames([
      "
      ...0000...
      ..000000..
      .00500500.
      .00077000.
      .00555500.
      0005555000
      0055555500
      0055555500
      .00555500.
      .00555500.
      ..000000..
      .77....77.
      ",
      "
      ...0000...
      ..000000..
      .00500500.
      .00077000.
      0005555000
      0055555500
      .00555500.
      .00555500.
      .00555500.
      .00555500.
      ..000000..
      ..77..77..
      ",
    ])
  }

  pub(crate) fn slide() -> Result<Bitmap> {
    Bitmap::parse(
      "
      ...0000000..
      77000000000.
      .00000000500
      .00000000077
      .00000000077
      .00000000500
      77000000000.
      ...0000000..
      ",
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

    assert_eq!(
      (
        images.len(),
        skin.fish[0] == skin.fish[1],
        Skin::fish().unwrap().map(|frame| frame.size()),
        Skin::orca().unwrap().map(|frame| frame.size()),
        Skin::penguin().unwrap().map(|frame| frame.size()),
        Skin::slide().unwrap().size(),
      ),
      (
        7,
        false,
        [Vec2::new(10.0, 6.0); 2],
        [Vec2::new(10.0, 9.0); 2],
        [Vec2::new(10.0, 12.0); 2],
        Vec2::new(12.0, 8.0),
      ),
    );
  }
}
