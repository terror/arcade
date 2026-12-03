use super::*;

#[derive(Component)]
#[require(Sprite)]
pub struct Animation {
  frames: Vec<Handle<Image>>,
  index: usize,
  timer: Timer,
}

impl Animation {
  #[must_use]
  pub fn new(frames: Vec<Handle<Image>>, period: f32) -> Self {
    Self {
      frames,
      index: 0,
      timer: Timer::from_seconds(period, TimerMode::Repeating),
    }
  }

  pub(crate) fn tick(
    time: Res<Time>,
    mut animations: Query<(&mut Animation, &mut Sprite)>,
  ) {
    for (mut animation, mut sprite) in &mut animations {
      if !animation.timer.tick(time.delta()).just_finished() {
        continue;
      }

      animation.index = (animation.index + 1)
        .checked_rem(animation.frames.len())
        .unwrap_or_default();

      if let Some(frame) = animation.frames.get(animation.index) {
        sprite.image = frame.clone();
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn tick() {
    let mut world = World::new();

    let mut images = Assets::<Image>::default();

    let frames =
      vec![images.add(Image::default()), images.add(Image::default())];

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(500));

    world.insert_resource(time);

    let entity = world.spawn(Animation::new(frames.clone(), 0.5)).id();

    for expected in [&frames[1], &frames[0]] {
      world.run_system_once(Animation::tick).unwrap();
      assert_eq!(&world.get::<Sprite>(entity).unwrap().image, expected);
    }
  }
}
