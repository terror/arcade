use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin(HashMap<Ink, Handle<Image>>);

impl Skin {
  pub(crate) fn bitmap(ink: Ink) -> Bitmap {
    let (light, _) = ink.shades();

    let mut bitmap = Art::brick(12, 12, ink);
    bitmap.fill(3, 3, 2, 2, light);
    bitmap
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Self {
    Self(
      Piece::INKS
        .into_iter()
        .map(|ink| (ink, images.add(Self::bitmap(ink).image())))
        .collect(),
    )
  }

  pub(crate) fn tile(&self, ink: Ink) -> Handle<Image> {
    self.0.get(&ink).cloned().unwrap_or_default()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn tile() {
    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images);

    assert_eq!(
      (
        images.len(),
        skin.tile(Ink::Cherry) == Handle::default(),
        skin.tile(Ink::Void) == Handle::default(),
      ),
      (5, false, true),
    );
  }
}
