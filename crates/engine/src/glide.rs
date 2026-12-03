use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
#[require(Transform)]
pub struct Glide {
  pub speed: f32,
  pub target: Vec2,
}

impl Glide {
  pub(crate) fn step(
    time: Res<Time>,
    mut glides: Query<(&Glide, &mut Transform)>,
  ) {
    for (glide, mut transform) in &mut glides {
      let position = transform
        .translation
        .truncate()
        .move_towards(glide.target, glide.speed * time.delta_secs());

      transform.translation = position.extend(transform.translation.z);
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn step() {
    #[track_caller]
    fn case(target: f32, expected: f32) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(500));

      world.insert_resource(time);

      let glide = world
        .spawn((
          Glide {
            speed: 4.0,
            target: Vec2::new(target, 0.0),
          },
          Transform::from_xyz(0.0, 0.0, 3.0),
        ))
        .id();

      world.run_system_once(Glide::step).unwrap();

      assert_eq!(
        world.get::<Transform>(glide).unwrap().translation,
        Vec3::new(expected, 0.0, 3.0),
      );
    }

    case(10.0, 2.0);
    case(1.0, 1.0);
    case(-10.0, -2.0);
  }
}
