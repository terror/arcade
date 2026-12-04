use super::*;

#[derive(Component)]
pub(crate) struct Snail;

impl Snail {
  const FINISH: f32 = 128.0;

  const PERIOD: f32 = 0.4;

  const START: f32 = -144.0;

  pub(crate) fn bundle(skin: &Skin) -> impl Bundle {
    let [frame, _] = &skin.snail;

    (
      Self,
      Animation::new(skin.snail.to_vec(), Self::PERIOD),
      Spot("snail"),
      Sprite::from_image(frame.clone()),
      Transform::from_xyz(Self::START, (1 - Screen::BAND).into(), 2.0),
    )
  }

  pub(crate) fn crawl(
    clock: Res<Clock>,
    mut snail: Single<&mut Transform, With<Snail>>,
  ) {
    snail.translation.x =
      Self::START + (Self::FINISH - Self::START) * clock.snail.fraction();
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn crawl() {
    #[track_caller]
    fn case(elapsed: u64, expected: Vec3) {
      let mut world = World::new();

      let mut clock = Clock::default();

      clock.snail.tick(Duration::from_millis(elapsed));

      world.insert_resource(clock);

      let snail = world.spawn(Snail::bundle(&Skin::default())).id();

      world.run_system_once(Snail::crawl).unwrap();

      assert_eq!(world.get::<Transform>(snail).unwrap().translation, expected);
    }

    case(0, Vec3::new(-144.0, -111.0, 2.0));
    case(7500, Vec3::new(-8.0, -111.0, 2.0));
    case(20_000, Vec3::new(128.0, -111.0, 2.0));
  }
}
