use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  crab: [Handle<Image>; 2],
  pub(crate) frog: [Handle<Image>; 2],
  pub(crate) plank: Handle<Image>,
  pub(crate) ripple: [Handle<Image>; 2],
  pub(crate) rotten: Handle<Image>,
  turtle: [Handle<Image>; 2],
}

impl Skin {
  pub(crate) fn frames(&self, kind: Kind) -> Vec<Handle<Image>> {
    match kind {
      Kind::Crab => self.crab.to_vec(),
      Kind::Turtle => self.turtle.to_vec(),
    }
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    Ok(Self {
      crab: Kind::Crab.frames()?.map(|frame| images.add(frame.image())),
      frog: Frog::frames()?.map(|frame| images.add(frame.image())),
      plank: images.add(Plank::bitmap(Plank::SOUND).image()),
      ripple: Ripple::frames().map(|frame| images.add(frame.image())),
      rotten: images.add(Plank::bitmap(Plank::ROTTEN).image()),
      turtle: Kind::Turtle
        .frames()?
        .map(|frame| images.add(frame.image())),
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
        skin.frames(Kind::Crab) == skin.crab,
        skin.frames(Kind::Turtle) == skin.turtle,
      ),
      (10, true, true),
    );
  }
}
