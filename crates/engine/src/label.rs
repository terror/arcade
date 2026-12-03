use super::*;

#[derive(Component)]
#[require(Sprite)]
pub struct Label {
  pub ink: Ink,
  pub scale: u8,
  pub text: String,
}

impl Label {
  pub fn new(text: impl Into<String>, ink: Ink, scale: u8) -> Self {
    Self {
      ink,
      scale,
      text: text.into(),
    }
  }

  pub(crate) fn render(
    mut images: ResMut<Assets<Image>>,
    mut labels: Query<(&Label, &mut Sprite), Changed<Label>>,
  ) -> Result<(), BevyError> {
    for (label, mut sprite) in &mut labels {
      let bitmap = Bitmap::text(&label.text, label.ink)?;
      sprite.custom_size = Some(bitmap.size() * f32::from(label.scale));
      sprite.image = images.add(bitmap.image());
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn render() {
    let mut app = App::new();

    app
      .init_resource::<Assets<Image>>()
      .add_systems(Update, Label::render);

    let label = app.world_mut().spawn(Label::new("foo", Ink::Bone, 2)).id();

    app.update();

    assert_eq!(
      app.world().get::<Sprite>(label).unwrap().custom_size,
      Some(Vec2::new(34.0, 14.0)),
    );
  }
}
