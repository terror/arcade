use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
#[require(Transient)]
pub(crate) struct Flight(pub(crate) Ink);

impl Flight {
  const REACH: f32 = 0.5;

  const SPARKS: u8 = 8;

  pub(crate) fn land(
    flights: Query<(Entity, &Flight, &Glide, &Transform)>,
    mut commands: Commands,
  ) {
    for (entity, flight, glide, transform) in &flights {
      if transform.translation.xy().distance(glide.target) <= Self::REACH {
        commands.entity(entity).despawn();
        Burst::spawn(&mut commands, glide.target, flight.0, Self::SPARKS);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, engine::Lifetime};

  #[test]
  fn land() {
    let mut world = World::new();

    let flights = [136.0, 100.0].map(|x| {
      world
        .spawn((
          Flight(Ink::Gold),
          Glide {
            speed: 1.0,
            target: Vec2::new(136.0, -4.0),
          },
          Transform::from_xyz(x, -4.0, 3.0),
        ))
        .id()
    });

    world.run_system_once(Flight::land).unwrap();

    let sparks = world.query::<&Lifetime>().iter(&world).count();

    assert_eq!(
      (
        flights.map(|flight| world.get_entity(flight).is_ok()),
        sparks,
      ),
      ([false, true], 8),
    );
  }
}
