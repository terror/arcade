use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin(HashMap<Look, [Handle<Image>; 2]>);

impl Skin {
  pub(crate) fn animate(
    frames: [Handle<Image>; 2],
    period: f32,
  ) -> (Animation, Sprite) {
    let [first, _] = &frames;

    let sprite = Sprite::from_image(first.clone());

    (Animation::new(frames.to_vec(), period), sprite)
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    Ok(Self(
      Look::all()
        .map(|look| {
          Ok((look, look.frames()?.map(|frame| images.add(frame.image()))))
        })
        .collect::<Result<HashMap<Look, [Handle<Image>; 2]>>>()?,
    ))
  }

  pub(crate) fn pose(&self, look: Look) -> (Animation, Sprite) {
    Self::animate(
      self.0.get(&look).cloned().unwrap_or_default(),
      look.period(),
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn pose() {
    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images).unwrap();

    let look = Look {
      kind: Kind::Mushroom,
      mood: Mood::Calm,
      stage: Stage::Bud,
    };

    let (_, sprite) = skin.pose(look);

    assert_eq!(
      (
        images.len(),
        skin.0.get(&look).map(|[first, _]| first),
        Skin::default().pose(look).1.image,
      ),
      (80, Some(&sprite.image), Handle::default()),
    );
  }
}
