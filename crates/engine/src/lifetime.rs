use super::*;

#[derive(Component)]
pub struct Lifetime(Timer);

impl Lifetime {
  pub(crate) fn expire(
    time: Res<Time>,
    mut commands: Commands,
    mut lifetimes: Query<(Entity, &mut Lifetime)>,
  ) {
    for (entity, mut lifetime) in &mut lifetimes {
      if lifetime.0.tick(time.delta()).is_finished() {
        commands.entity(entity).despawn();
      }
    }
  }

  #[must_use]
  pub fn new(seconds: f32) -> Self {
    Self(Timer::from_seconds(seconds, TimerMode::Once))
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn expire() {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(500));

    world.insert_resource(time);

    let entities =
      [0.4, 0.6].map(|seconds| world.spawn(Lifetime::new(seconds)).id());

    world.run_system_once(Lifetime::expire).unwrap();

    assert_eq!(
      entities.map(|entity| world.get_entity(entity).is_ok()),
      [false, true],
    );
  }
}
