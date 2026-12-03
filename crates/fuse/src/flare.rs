use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Flare {
  pub(crate) dud: bool,
}

impl Flare {
  const INKS: [Ink; 8] = [
    Ink::Aqua,
    Ink::Azure,
    Ink::Bone,
    Ink::Cherry,
    Ink::Gold,
    Ink::Lime,
    Ink::Orchid,
    Ink::Violet,
  ];

  const JOLT: f32 = 2.0;

  const PUFF: u8 = 4;

  const SPARKS: u8 = 12;

  const TRAIL: f32 = 0.12;

  pub(crate) fn fly(
    flares: Query<(Entity, &Flare, &Glide, &Transform)>,
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut shake: ResMut<Shake>,
  ) {
    for (entity, flare, glide, transform) in &flares {
      let position = transform.translation.truncate();

      if position != glide.target {
        commands.spawn((
          Lifetime::new(Self::TRAIL),
          Sprite::from_color(Ink::Ember, Vec2::splat(2.0)),
          Transform::from_translation(position.extend(3.0)),
        ));

        continue;
      }

      commands.entity(entity).despawn();

      if flare.dud {
        Burst::spawn(&mut commands, position, Ink::Mist, Self::PUFF);
      } else {
        let ink = rng.pick(&Self::INKS).unwrap_or(Ink::Gold);
        Burst::spawn(&mut commands, position, ink, Self::SPARKS);
        commands.spawn(Sound::Pop);
        shake.jolt(Self::JOLT);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn fly() {
    #[track_caller]
    fn case(x: f32, dud: bool, expected: (usize, usize, &[Sound])) {
      let mut world = World::new();

      world.insert_resource(Rng::new(1));
      world.init_resource::<Shake>();

      world.spawn((
        Flare { dud },
        Glide {
          speed: 1.0,
          target: Vec2::new(8.0, 0.0),
        },
        Transform::from_xyz(x, 0.0, 4.0),
      ));

      world.run_system_once(Flare::fly).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          world.query::<&Flare>().iter(&world).count(),
          world.query::<&Lifetime>().iter(&world).count(),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case(0.0, false, (1, 1, &[]));
    case(8.0, false, (0, 12, &[Sound::Pop]));
    case(8.0, true, (0, 4, &[]));
  }
}
