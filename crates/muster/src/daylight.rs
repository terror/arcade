use super::*;

#[derive(Component)]
#[require(Sprite)]
pub(crate) struct Daylight;

impl Daylight {
  const LOW: f32 = 0.3;

  pub(crate) const SIZE: Vec2 = Vec2::new(100.0, 4.0);

  pub(crate) fn drain(
    bar: Single<
      (Entity, &mut Sprite, &mut Transform, Has<Spot>),
      With<Daylight>,
    >,
    round: Res<Round>,
    mut commands: Commands,
  ) {
    let (entity, mut sprite, mut transform, spotted) = bar.into_inner();

    match (round.running(), spotted) {
      (true, false) => {
        commands.entity(entity).insert(Spot("light"));
      }
      (false, true) => {
        commands.entity(entity).remove::<Spot>();
      }
      _ => {}
    }

    let left = round.dusk.fraction_remaining();

    let size = Vec2::new((Self::SIZE.x * left).ceil(), Self::SIZE.y);

    if sprite.custom_size == Some(size) {
      return;
    }

    let ink = if left < Self::LOW {
      Ink::Ember
    } else {
      Ink::Gold
    };

    sprite.color = ink.into();
    sprite.custom_size = Some(size);
    transform.translation.x = (size.x - Self::SIZE.x) / 2.0;
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn drain() {
    #[track_caller]
    fn case(elapsed: u64, expected: (Ink, f32, f32, bool)) {
      let mut world = World::new();

      let mut round = Round {
        dealt: elapsed > 0,
        ..default()
      };

      round.dusk.tick(Duration::from_secs(elapsed));

      world.insert_resource(round);

      let bar = world
        .spawn((
          Daylight,
          Sprite::from_color(Ink::Void, Daylight::SIZE),
          Transform::from_xyz(0.0, -112.0, 1.0),
        ))
        .id();

      if elapsed == 0 {
        world.entity_mut(bar).insert(Spot("foo"));
      }

      world.run_system_once(Daylight::drain).unwrap();

      let sprite = world.get::<Sprite>(bar).unwrap();

      assert_eq!(
        (
          sprite.color,
          sprite.custom_size,
          world.get::<Transform>(bar).unwrap().translation,
          world.get::<Spot>(bar).map(|spot| spot.0),
        ),
        (
          expected.0.into(),
          Some(Vec2::new(expected.1, 4.0)),
          Vec3::new(expected.2, -112.0, 1.0),
          expected.3.then_some("light"),
        ),
      );
    }

    case(0, (Ink::Void, 100.0, 0.0, false));
    case(6, (Ink::Gold, 50.0, -25.0, true));
    case(9, (Ink::Ember, 25.0, -37.5, true));
    case(12, (Ink::Ember, 0.0, -50.0, true));
  }
}
