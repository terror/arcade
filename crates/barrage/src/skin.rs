use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  pub(crate) bomb: Handle<Image>,
  pub(crate) burst: Handle<Image>,
  dart: [Handle<Image>; 2],
  orb: [Handle<Image>; 2],
  pub(crate) ship: Handle<Image>,
  pub(crate) shot: Handle<Image>,
  spinner: [Handle<Image>; 2],
}

impl Skin {
  pub(crate) fn bomb() -> Bitmap {
    let mut bitmap = Bitmap::new(2, 6);
    bitmap.fill(0, 0, 2, 4, Ink::Orchid);
    bitmap.fill(0, 4, 2, 2, Ink::Bone);
    bitmap
  }

  fn burst() -> Result<Bitmap> {
    Bitmap::parse(
      "
      8......8
      .8.77.8.
      ..7557..
      .775577.
      .775577.
      ..7557..
      .8.77.8.
      8......8
      ",
    )
  }

  fn drone(
    images: &mut Assets<Image>,
    kind: Kind,
  ) -> Result<[Handle<Image>; 2]> {
    Ok(kind.frames()?.map(|frame| images.add(frame.image())))
  }

  pub(crate) fn frames(&self, kind: Kind) -> Vec<Handle<Image>> {
    match kind {
      Kind::Dart => self.dart.to_vec(),
      Kind::Orb => self.orb.to_vec(),
      Kind::Spinner => self.spinner.to_vec(),
    }
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    Ok(Self {
      bomb: images.add(Self::bomb().image()),
      burst: images.add(Self::burst()?.image()),
      dart: Self::drone(images, Kind::Dart)?,
      orb: Self::drone(images, Kind::Orb)?,
      ship: images.add(Self::ship()?.image()),
      shot: images.add(Self::shot().image()),
      spinner: Self::drone(images, Kind::Spinner)?,
    })
  }

  pub(crate) fn ship() -> Result<Bitmap> {
    Bitmap::parse(
      "
      ......55......
      ......55......
      .....5665.....
      .....6666.....
      ..6.666666.6..
      ..6666ee6666..
      .66666ee66666.
      66666666666666
      666.666666.666
      .f...f..f...f.
      ",
    )
  }

  pub(crate) fn shot() -> Bitmap {
    let mut bitmap = Bitmap::new(2, 6);
    bitmap.fill(0, 0, 2, 2, Ink::Bone);
    bitmap.fill(0, 2, 2, 4, Ink::Gold);
    bitmap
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
        Skin::ship().unwrap().size(),
        skin.frames(Kind::Orb) == skin.orb,
      ),
      (10, Ship::SIZE, true),
    );
  }
}
