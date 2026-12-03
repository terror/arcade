use super::*;

#[derive(Component)]
#[require(Sprite)]
pub struct Canvas(pub Bitmap);

impl Canvas {
  pub(crate) fn paint(
    mut canvases: Query<(&Canvas, &mut Sprite), Changed<Canvas>>,
    mut images: ResMut<Assets<Image>>,
  ) {
    for (canvas, mut sprite) in &mut canvases {
      sprite.image = images.add(canvas.0.image());
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn paint() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    let canvas = world.spawn(Canvas(Bitmap::new(2, 1))).id();

    world.run_system_once(Canvas::paint).unwrap();

    let image = world.get::<Sprite>(canvas).unwrap().image.clone();

    assert_eq!(
      world
        .resource::<Assets<Image>>()
        .get(&image)
        .map(Image::size),
      Some(UVec2::new(2, 1)),
    );
  }
}
