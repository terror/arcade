use super::*;

#[derive(Component, Debug, PartialEq)]
#[require(Depth, Transient)]
pub(crate) struct Wolf {
  pub(crate) lair: Vec2,
  pub(crate) prey: Option<Entity>,
  pub(crate) spooked: bool,
}

impl Wolf {
  const DEBUT: u8 = 5;

  const DEN: f32 = 1.0;

  const FLIGHT: f32 = 120.0;

  const GRAB: f32 = 6.0;

  const HAUL: f32 = 38.0;

  const JAWS: Vec2 = Vec2::new(0.0, -2.0);

  const JOLT: f32 = 4.0;

  pub(crate) const NERVE: f32 = 72.0;

  const PENALTY: Duration = Duration::from_secs(8);

  const SPARKS: u8 = 8;

  const STALK: f32 = 46.0;

  pub(crate) fn arrive(
    skin: Res<Skin>,
    time: Res<Time>,
    wolves: Query<(), With<Wolf>>,
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut round: ResMut<Round>,
  ) {
    if round.number < Self::DEBUT
      || !round.dealt
      || !wolves.is_empty()
      || !round.wolf.tick(time.delta()).is_finished()
    {
      return;
    }

    round.wolf.reset();

    let along = rng.roll() * 2.0 - 1.0;

    let lair = rng
      .pick(&[
        Vec2::new(-Meadow::EDGE.x, along * 80.0),
        Vec2::new(along * 90.0 - 50.0, Meadow::EDGE.y),
        Vec2::new(along * 90.0 - 50.0, -Meadow::EDGE.y),
      ])
      .unwrap_or(Dog::HOME);

    Burst::spawn(&mut commands, lair, Ink::Violet, Self::SPARKS);
    commands.spawn(Sound::Pop);

    commands.spawn((
      Self {
        lair,
        prey: None,
        spooked: false,
      },
      Gait {
        frames: skin.wolf.clone(),
        ..default()
      },
      Sprite::from_image(skin.wolf[0].clone()),
      Transform::from_translation(lair.extend(3.0)),
    ));
  }

  pub(crate) fn prowl(
    time: Res<Time>,
    mut commands: Commands,
    mut round: ResMut<Round>,
    mut shake: ResMut<Shake>,
    mut sheep: Query<(Entity, &mut Sheep, &mut Transform), Without<Wolf>>,
    mut wolves: Query<
      (Entity, &mut Wolf, &mut Transform, &mut Gait),
      Without<Sheep>,
    >,
  ) {
    for (entity, mut wolf, mut transform, mut gait) in &mut wolves {
      let position = transform.translation.xy();

      let freed = if wolf.spooked { wolf.prey.take() } else { None };

      if let Some((_, mut prey, _)) =
        freed.and_then(|prey| sheep.get_mut(prey).ok())
      {
        prey.mood = Mood::Grazing;
        commands.spawn(Sound::Chime);
      }

      let quarry = sheep
        .iter()
        .filter(|(_, sheep, _)| sheep.mood.herdable())
        .max_by(|a, b| a.1.range.total_cmp(&b.1.range))
        .map(|(entity, _, transform)| (entity, transform.translation.xy()));

      let (target, speed) = if wolf.spooked {
        (wolf.lair, Self::FLIGHT)
      } else if wolf.prey.is_some() {
        (wolf.lair, Self::HAUL)
      } else {
        (quarry.map_or(wolf.lair, |(_, at)| at), Self::STALK)
      };

      let next = position.move_towards(target, speed * time.delta_secs());

      gait.advance(next - position);

      transform.translation = next.extend(transform.translation.z);

      let home = next.distance(wolf.lair) < Self::DEN;

      match (wolf.prey, quarry) {
        (Some(prey), _) if home => {
          commands.entity(prey).despawn();
          commands.entity(entity).despawn();
          round.dusk.tick(Self::PENALTY);
          shake.jolt(Self::JOLT);
        }
        (Some(prey), _) => {
          if let Ok((_, _, mut carried)) = sheep.get_mut(prey) {
            carried.translation =
              (next + Self::JAWS).extend(carried.translation.z);
          }
        }
        (None, _) if wolf.spooked && home => {
          commands.entity(entity).despawn();
        }
        (None, Some((quarry, at)))
          if !wolf.spooked && next.distance(at) < Self::GRAB =>
        {
          wolf.prey = Some(quarry);

          if let Ok((_, mut caught, _)) = sheep.get_mut(quarry) {
            caught.mood = Mood::Carried;
          }

          commands.spawn(Sound::Hurt);
        }
        _ => {}
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn arrive() {
    #[track_caller]
    fn case(
      number: u8,
      dealt: bool,
      elapsed: u64,
      expected: (Vec<Vec3>, Vec<Sound>),
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(Rng::new(0));
      world.insert_resource(Round {
        dealt,
        ..Round::new(number)
      });
      world.insert_resource(time);
      world.init_resource::<Skin>();

      for _ in 0..2 {
        world.run_system_once(Wolf::arrive).unwrap();
      }

      assert_eq!(
        (
          world
            .query_filtered::<&Transform, With<Wolf>>()
            .iter(&world)
            .map(|transform| transform.translation)
            .collect::<Vec<Vec3>>(),
          world
            .query::<&Sound>()
            .iter(&world)
            .copied()
            .collect::<Vec<Sound>>(),
        ),
        expected,
      );
    }

    case(4, true, 9000, (vec![], vec![]));
    case(5, false, 9000, (vec![], vec![]));
    case(5, true, 4000, (vec![], vec![]));

    case(
      5,
      true,
      9000,
      (vec![Vec3::new(-139.989_01, 90.0, 3.0)], vec![Sound::Pop]),
    );
  }

  #[test]
  fn prowl() {
    #[track_caller]
    fn case(
      wolf: (f32, bool, bool),
      mood: Mood,
      hunter: Option<(f32, bool)>,
      quarry: Option<(Mood, Vec3)>,
      penalty: f32,
      sounds: &[Sound],
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(250));

      world.insert_resource(time);
      world.init_resource::<Round>();
      world.init_resource::<Shake>();

      world.spawn((
        Sheep {
          range: 10.0,
          ..Sheep::new(Kind::Ewe, 9.0)
        },
        Transform::from_xyz(-90.0, 0.0, 3.0),
      ));

      let prey = world
        .spawn((
          Sheep {
            mood,
            range: 140.0,
            ..Sheep::new(Kind::Ewe, 9.0)
          },
          Transform::from_xyz(40.0, 0.0, 3.0),
        ))
        .id();

      let (x, carrying, spooked) = wolf;

      let wolf = world
        .spawn((
          Wolf {
            lair: Vec2::ZERO,
            prey: carrying.then_some(prey),
            spooked,
          },
          Gait::default(),
          Transform::from_xyz(x, 0.0, 3.0),
        ))
        .id();

      world.run_system_once(Wolf::prowl).unwrap();

      let played = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          world
            .get::<Wolf>(wolf)
            .map(|wolf| wolf.prey.is_some())
            .zip(world.get::<Transform>(wolf).map(|at| at.translation.x))
            .map(|(carrying, x)| (x, carrying)),
          world
            .get::<Sheep>(prey)
            .map(|sheep| sheep.mood)
            .zip(world.get::<Transform>(prey).map(|at| at.translation)),
          world.resource::<Round>().dusk.elapsed_secs(),
          played.as_slice(),
        ),
        (hunter, quarry, penalty, sounds),
      );
    }

    let stays = |mood| Some((mood, Vec3::new(40.0, 0.0, 3.0)));

    case(
      (0.0, false, false),
      Mood::Grazing,
      Some((11.5, false)),
      stays(Mood::Grazing),
      0.0,
      &[],
    );

    case(
      (30.0, false, false),
      Mood::Sulking,
      Some((40.0, true)),
      stays(Mood::Carried),
      0.0,
      &[Sound::Hurt],
    );

    case(
      (30.0, true, false),
      Mood::Carried,
      Some((20.5, true)),
      Some((Mood::Carried, Vec3::new(20.5, -2.0, 3.0))),
      0.0,
      &[],
    );

    case((0.5, true, false), Mood::Carried, None, None, 8.0, &[]);

    case(
      (60.0, true, true),
      Mood::Carried,
      Some((30.0, false)),
      stays(Mood::Grazing),
      0.0,
      &[Sound::Chime],
    );

    case(
      (20.0, false, true),
      Mood::Grazing,
      None,
      stays(Mood::Grazing),
      0.0,
      &[],
    );

    case(
      (0.0, false, false),
      Mood::Penned(0),
      Some((-11.5, false)),
      stays(Mood::Penned(0)),
      0.0,
      &[],
    );
  }
}
