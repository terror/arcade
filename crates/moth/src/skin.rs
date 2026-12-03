use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  pub(crate) firefly: [Handle<Image>; 2],
  pub(crate) lamp: [Handle<Image>; 4],
  pub(crate) moth: [Handle<Image>; 2],
  pub(crate) zapper: [Handle<Image>; 2],
}

impl Skin {
  const GLOW: [[&str; 3]; 4] = [
    ["2", "2", "3"],
    ["f", "6", "7"],
    ["6", "7", "8"],
    ["7", "8", "5"],
  ];

  const LANTERN: &str = "
    .....3.....
    ....333....
    ...33333...
    ..rrrrrrr..
    .rrmmmmmrr.
    .rmmwwwmmr.
    rrmwwwwwmrr
    rmmwwwwwmmr
    rmmwwwwwmmr
    rmmwwwwwmmr
    rrmwwwwwmrr
    .rmmwwwmmr.
    .rrmmmmmrr.
    ..rrrrrrr..
    ...33333...
    ....333....
    .....3.....
    ";

  const RING: i16 = 40;

  const SPARK: [&str; 3] = ["c", "b", "5"];

  pub(crate) fn firefly() -> Result<[Bitmap; 2]> {
    Self::frames([
      "
      ..9..
      .989.
      98589
      .989.
      ..9..
      ",
      "
      .....
      ..a..
      .a9a.
      ..a..
      .....
      ",
    ])
  }

  fn frames(art: [&str; 2]) -> Result<[Bitmap; 2]> {
    let [first, second] = art.map(Bitmap::parse);
    Ok([first?, second?])
  }

  pub(crate) fn lamp(level: usize) -> Result<Bitmap> {
    Self::lantern(Self::GLOW[level.min(Self::GLOW.len() - 1)], level > 0)
  }

  fn lantern(glow: [&str; 3], ring: bool) -> Result<Bitmap> {
    let [rim, body, core] = glow;

    let art = Bitmap::parse(
      &Self::LANTERN
        .replace('r', rim)
        .replace('m', body)
        .replace('w', core),
    )?;

    let size = Self::RING.unsigned_abs() * 2 + 1;

    let mut bitmap = Bitmap::new(size, size);

    if ring {
      bitmap.ring(I16Vec2::ZERO, Self::RING, Ink::Dusk);
    }

    bitmap.stamp(&art, 0, 0);

    Ok(bitmap)
  }

  pub(crate) fn moth() -> Result<[Bitmap; 2]> {
    Self::frames([
      "
      .44...3.3...44.
      4554...3...4554
      45e54.555.45e54
      455554050455554
      .4555455545554.
      ..45544544554..
      ...44..5..44...
      .......4.......
      ",
      "
      ......3.3......
      .......3.......
      ..44..555..44..
      .4554405044554.
      455554555455554
      45e554454455e54
      4554...5...4554
      .44....4....44.
      ",
    ])
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    let mut add = |frame: Bitmap| images.add(frame.image());

    Ok(Self {
      firefly: Self::firefly()?.map(&mut add),
      lamp: [
        Self::lamp(0)?,
        Self::lamp(1)?,
        Self::lamp(2)?,
        Self::lamp(3)?,
      ]
      .map(&mut add),
      moth: Self::moth()?.map(&mut add),
      zapper: Self::zapper()?.map(&mut add),
    })
  }

  pub(crate) fn zapper() -> Result<[Bitmap; 2]> {
    Ok([Self::lamp(3)?, Self::lantern(Self::SPARK, true)?])
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    let mut images = Assets::<Image>::default();

    Skin::new(&mut images).unwrap();

    let [lit, spark] = Skin::zapper().unwrap();

    assert_eq!(
      (
        images.len(),
        Skin::lamp(0).unwrap().pixels().count(),
        lit.pixels().count(),
        lit.size(),
        spark.size(),
        Skin::moth().unwrap().map(|frame| frame.size()),
        Skin::firefly().unwrap().map(|frame| frame.size()),
      ),
      (
        10,
        123,
        363,
        Vec2::splat(Lantern::REACH * 2.0 + 1.0),
        Vec2::splat(81.0),
        [Vec2::new(15.0, 8.0); 2],
        [Vec2::splat(5.0); 2],
      ),
    );
  }
}
