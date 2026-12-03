use super::*;

#[derive(Component)]
pub(crate) struct Gauge;

impl Gauge {
  pub(crate) const BASE: Vec2 = Vec2::new(-138.0, 24.0);

  pub(crate) const SIZE: Vec2 = Vec2::new(8.0, 56.0);

  pub(crate) fn draw(
    clock: Res<Clock>,
    gauge: Single<(&mut Sprite, &mut Transform), With<Gauge>>,
  ) {
    let (mut sprite, mut transform) = gauge.into_inner();

    let left = clock.0.fraction_remaining();

    let ink = if left > 0.5 {
      Ink::Lime
    } else if left > 0.25 {
      Ink::Gold
    } else {
      Ink::Cherry
    };

    let height = (Self::SIZE.y * left).ceil();

    sprite.color = ink.into();
    sprite.custom_size = Some(Vec2::new(Self::SIZE.x, height));
    transform.translation.y = Self::BASE.y + height / 2.0;
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn draw() {
    #[track_caller]
    fn case(elapsed: u64, expected: (Ink, f32, f32)) {
      let mut world = World::new();

      let mut clock = Clock::default();
      clock.0.tick(Duration::from_millis(elapsed));

      world.insert_resource(clock);

      let gauge = world.spawn((Gauge, Sprite::default())).id();

      world.run_system_once(Gauge::draw).unwrap();

      let sprite = world.get::<Sprite>(gauge).unwrap();

      assert_eq!(
        (
          sprite.color,
          sprite.custom_size,
          world.get::<Transform>(gauge).unwrap().translation.y,
        ),
        (
          expected.0.into(),
          Some(Vec2::new(8.0, expected.1)),
          expected.2,
        ),
      );
    }

    case(0, (Ink::Lime, 56.0, 52.0));
    case(3600, (Ink::Gold, 23.0, 35.5));
    case(6000, (Ink::Cherry, 0.0, 24.0));
  }
}
