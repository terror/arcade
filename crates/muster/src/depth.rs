use super::*;

#[derive(Component, Default)]
#[require(Transform)]
pub(crate) struct Depth;

impl Depth {
  const BASE: f32 = 3.0;

  const SLOPE: f32 = 0.005;

  pub(crate) fn sort(mut actors: Query<&mut Transform, With<Depth>>) {
    for mut transform in &mut actors {
      transform.translation.z =
        Self::BASE - transform.translation.y * Self::SLOPE;
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sort() {
    let mut world = World::new();

    let actors = [-40.0, 40.0]
      .map(|y| world.spawn((Depth, Transform::from_xyz(0.0, y, 0.0))).id());

    world.run_system_once(Depth::sort).unwrap();

    assert_eq!(
      actors.map(|actor| world.get::<Transform>(actor).unwrap().translation.z),
      [3.2, 2.8],
    );
  }
}
