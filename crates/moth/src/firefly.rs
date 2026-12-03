use super::*;

#[derive(Component)]
#[require(Prop)]
pub(crate) struct Firefly;

impl Firefly {
  const BLINK: f32 = 0.35;

  pub(crate) const POINTS: u32 = 25;

  const REACH: f32 = 14.0;

  pub(crate) fn catch(
    fireflies: Query<(Entity, &Transform), With<Firefly>>,
    flier: Single<(&Flier, &Transform)>,
    mut climb: ResMut<Climb>,
    mut commands: Commands,
  ) {
    let (flier, transform) = *flier;

    if flier.latch.is_some() {
      return;
    }

    let position = transform.translation.xy();

    for (firefly, at) in &fireflies {
      let at = at.translation.xy();

      if at.distance(position) <= Self::REACH {
        climb.bonus += Self::POINTS;
        commands.entity(firefly).despawn();
        Burst::spawn(&mut commands, at, Ink::Lime, 6);
        commands.spawn(Sound::Chime);
      }
    }
  }

  pub(crate) fn spawn(commands: &mut Commands, skin: &Skin, at: Vec2) {
    commands.spawn((
      Self,
      Animation::new(skin.firefly.to_vec(), Self::BLINK),
      Sprite::from_image(skin.firefly[0].clone()),
      Transform::from_translation(at.extend(2.0)),
    ));
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn catch() {
    #[track_caller]
    fn case(latched: bool, x: f32, expected: (u32, usize, &[Sound])) {
      let mut world = World::new();

      world.init_resource::<Climb>();

      let latch = latched.then(|| world.spawn_empty().id());

      world.spawn((
        Flier { latch, ..default() },
        Transform::from_xyz(x, 0.0, 3.0),
      ));

      Firefly::spawn(&mut world.commands(), &Skin::default(), Vec2::ZERO);

      world.flush();

      world.run_system_once(Firefly::catch).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          world.resource::<Climb>().bonus,
          world.query::<&Firefly>().iter(&world).count(),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case(false, 16.0, (0, 1, &[]));
    case(true, 6.0, (0, 1, &[]));
    case(false, 6.0, (25, 0, &[Sound::Chime]));
  }
}
