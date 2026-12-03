use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Droplet;

impl Droplet {
  const LIFETIME: f32 = 2.0;

  const REACH: f32 = 17.0;

  const SIZE: Vec2 = Vec2::new(2.0, 5.0);

  pub(crate) const SPEED: f32 = 240.0;

  pub(crate) fn bundle(at: Vec2) -> impl Bundle {
    (
      Self,
      Body {
        velocity: Vec2::NEG_Y * Self::SPEED,
        ..default()
      },
      Lifetime::new(Self::LIFETIME),
      Sprite::from_color(Ink::Aqua, Self::SIZE),
      Transform::from_translation(at.extend(3.0)),
    )
  }

  pub(crate) fn fall(
    droplets: Query<(Entity, &Transform), With<Droplet>>,
    mut commands: Commands,
    mut garden: ResMut<Garden>,
  ) {
    for (entity, transform) in &droplets {
      let at = transform.translation.xy();

      if at.y > Garden::RIM {
        continue;
      }

      let pot = Garden::COLUMNS
        .into_iter()
        .position(|column| (at.x - f32::from(column)).abs() < Self::REACH);

      if let Some(index) = pot {
        garden.0[index].soak();
      } else if at.y > Garden::SILL {
        continue;
      }

      Burst::spawn(&mut commands, at, Ink::Aqua, 2);
      commands.entity(entity).despawn();
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn fall() {
    #[track_caller]
    fn case(x: f32, y: f32, expected: (usize, [f32; 5], usize)) {
      let mut world = World::new();

      world.init_resource::<Garden>();

      world.spawn(Droplet::bundle(Vec2::new(x, y)));

      world.run_system_once(Droplet::fall).unwrap();

      assert_eq!(
        (
          world.query::<&Droplet>().iter(&world).count(),
          world.resource::<Garden>().0.map(|planter| planter.moisture),
          world
            .query_filtered::<(), (With<Lifetime>, Without<Droplet>)>()
            .iter(&world)
            .count(),
        ),
        expected,
      );
    }

    case(0.0, -60.0, (1, [50.0; 5], 0));
    case(60.0, -71.0, (0, [50.0, 50.0, 50.0, 54.0, 50.0], 2));
    case(25.0, -71.0, (1, [50.0; 5], 0));
    case(25.0, -85.0, (0, [50.0; 5], 2));
  }
}
