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
    mut round: ResMut<Round>,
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
        let planter = &mut garden.0[index];

        planter.soak();

        if planter.alive {
          round.streak = match planter.kind {
            Kind::Cactus => 0,
            Kind::Flower => round.streak + 1,
          };
        }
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
    fn case(
      planter: Planter,
      x: f32,
      y: f32,
      expected: (usize, [f32; 5], usize, u32),
    ) {
      let mut world = World::new();

      let mut garden = Garden::default();

      garden.0[3] = planter;

      world.insert_resource(garden);

      world.insert_resource(Round {
        streak: 2,
        ..default()
      });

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
          world.resource::<Round>().streak,
        ),
        expected,
      );
    }

    let flower = Planter::default();

    case(flower, 0.0, -60.0, (1, [50.0; 5], 0, 2));
    case(
      flower,
      60.0,
      -71.0,
      (0, [50.0, 50.0, 50.0, 54.0, 50.0], 2, 3),
    );
    case(flower, 25.0, -71.0, (1, [50.0; 5], 0, 2));
    case(flower, 25.0, -85.0, (0, [50.0; 5], 2, 2));

    case(
      Planter::cactus(),
      60.0,
      -71.0,
      (0, [50.0, 50.0, 50.0, 6.0, 50.0], 2, 0),
    );

    case(
      Planter {
        alive: false,
        ..default()
      },
      60.0,
      -71.0,
      (0, [50.0; 5], 2, 2),
    );
  }
}
