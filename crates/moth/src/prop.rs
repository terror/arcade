use super::*;

#[derive(Component, Default)]
#[require(Transform)]
pub(crate) struct Prop;

impl Prop {
  const DEPTH: f32 = 150.0;

  pub(crate) fn sink(
    shift: In<f32>,
    mut commands: Commands,
    mut props: Query<(Entity, &mut Transform), With<Prop>>,
  ) {
    if *shift <= 0.0 {
      return;
    }

    for (prop, mut transform) in &mut props {
      transform.translation.y -= *shift;

      if transform.translation.y < -Self::DEPTH {
        commands.entity(prop).despawn();
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sink() {
    #[track_caller]
    fn case(shift: f32, expected: &[f32]) {
      let mut world = World::new();

      for y in [-148.0, 20.0] {
        world.spawn((Prop, Transform::from_xyz(0.0, y, 1.0)));
      }

      world.run_system_once_with(Prop::sink, shift).unwrap();

      assert_eq!(
        world
          .query_filtered::<&Transform, With<Prop>>()
          .iter(&world)
          .map(|transform| transform.translation.y)
          .collect::<Vec<f32>>(),
        expected,
      );
    }

    case(0.0, &[-148.0, 20.0]);
    case(4.0, &[16.0]);
  }
}
