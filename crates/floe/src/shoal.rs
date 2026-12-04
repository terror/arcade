use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Shoal(pub(crate) Timer);

impl Shoal {
  const LIMIT: usize = 5;

  const OPENING: [I16Vec2; 2] = [I16Vec2::new(4, 0), I16Vec2::new(4, 4)];

  const PERIOD: f32 = 2.2;

  const POP: f32 = 0.6;

  const REACH: f32 = 8.0;

  const RISE: f32 = 18.0;

  const STOCK: usize = 2;

  pub(crate) fn catch(
    fish: Query<(Entity, &Transform), With<Fish>>,
    penguin: Single<(&mut Penguin, &Transform)>,
    mut commands: Commands,
    mut round: ResMut<Round>,
  ) {
    let (mut penguin, transform) = penguin.into_inner();

    if penguin.sink.is_some() {
      return;
    }

    for (entity, at) in &fish {
      let at = at.translation.xy();

      if at.distance(transform.translation.xy()) >= Self::REACH {
        continue;
      }

      let combo = if penguin.sliding() {
        penguin.combo + 1
      } else {
        0
      };

      penguin.combo = combo;

      commands.entity(entity).despawn();
      commands.spawn(Sound::Coin);

      commands.spawn((
        Body {
          velocity: Vec2::Y * Self::RISE,
          ..default()
        },
        Label::new(format!("+{}", round.bank(combo)), Ink::Ember, 1),
        Lifetime::new(Self::POP),
        Transform::from_translation(at.extend(6.0)),
        Transient,
      ));

      Burst::spawn(&mut commands, at, Ink::Gold, 6);
    }
  }

  pub(crate) fn flop(
    fish: Query<&Fish>,
    ice: Res<Ice>,
    penguin: Single<&Penguin>,
    time: Res<Time>,
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut shoal: ResMut<Shoal>,
  ) {
    let limit = (Self::STOCK + usize::try_from(ice.ring).unwrap_or_default())
      .min(Self::LIMIT);

    if fish.iter().count() >= limit
      || !shoal.0.tick(time.delta()).just_finished()
    {
      return;
    }

    let taken = fish
      .iter()
      .map(|fish| fish.0)
      .chain([penguin.cell])
      .collect::<Vec<I16Vec2>>();

    if let Some(cell) = ice.pick(&mut rng, Tile::Solid, &taken) {
      Self::spawn(&mut commands, cell);
    }
  }

  pub(crate) fn sink(
    fish: Query<(Entity, &Fish)>,
    ice: Res<Ice>,
    mut commands: Commands,
  ) {
    for (entity, fish) in &fish {
      if !ice.tiles.contains_key(&fish.0) {
        commands.entity(entity).despawn();

        Burst::spawn(
          &mut commands,
          Sea::GRID.center(fish.0).as_vec2(),
          Ink::Aqua,
          4,
        );
      }
    }
  }

  fn spawn(commands: &mut Commands, cell: I16Vec2) {
    commands.spawn((
      Fish(cell),
      Spot("catch"),
      Transform::from_translation(
        Sea::GRID.center(cell).as_vec2().extend(Fish::LAYER),
      ),
    ));
  }

  pub(crate) fn stock(mut commands: Commands) {
    for offset in Self::OPENING {
      Self::spawn(&mut commands, Sea::START + offset);
    }
  }
}

impl Default for Shoal {
  fn default() -> Self {
    Self(Timer::from_seconds(Self::PERIOD, TimerMode::Repeating))
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn fish(world: &mut World) -> Vec<Vec3> {
    let mut fish = world
      .query_filtered::<&Transform, With<Fish>>()
      .iter(world)
      .map(|transform| transform.translation)
      .collect::<Vec<Vec3>>();

    fish.sort_by(|a, b| a.y.total_cmp(&b.y));

    fish
  }

  #[test]
  fn catch() {
    #[track_caller]
    fn case(
      x: f32,
      penguin: Penguin,
      expected: (usize, Round, u32, Vec<String>, Vec<Sound>),
    ) {
      let mut world = World::new();

      world.init_resource::<Round>();

      let penguin = world
        .spawn((penguin, Transform::from_xyz(x, 0.0, 4.0)))
        .id();

      world.run_system_once(Shoal::stock).unwrap();
      world.run_system_once(Shoal::catch).unwrap();

      assert_eq!(
        (
          fish(&mut world).len(),
          *world.resource::<Round>(),
          world.get::<Penguin>(penguin).unwrap().combo,
          world
            .query::<&Label>()
            .iter(&world)
            .map(|label| label.text.clone())
            .collect::<Vec<String>>(),
          world
            .query::<&Sound>()
            .iter(&world)
            .copied()
            .collect::<Vec<Sound>>(),
        ),
        expected,
      );
    }

    let sliding = || {
      let mut penguin = Penguin {
        combo: 1,
        ..default()
      };

      penguin.dash.reset();
      penguin
    };

    let sunk = Penguin {
      sink: Some(Timer::default()),
      ..default()
    };

    case(
      39.0,
      Penguin::default(),
      (2, Round::default(), 0, vec![], vec![]),
    );

    case(
      41.0,
      Penguin {
        combo: 1,
        ..default()
      },
      (
        1,
        Round { fish: 1, score: 10 },
        0,
        vec!["+10".into()],
        vec![Sound::Coin],
      ),
    );

    case(
      50.0,
      sliding(),
      (
        1,
        Round { fish: 1, score: 30 },
        2,
        vec!["+30".into()],
        vec![Sound::Coin],
      ),
    );

    case(48.0, sunk, (2, Round::default(), 0, vec![], vec![]));
  }

  #[test]
  fn flop() {
    #[track_caller]
    fn case(elapsed: u64, ring: i16, expected: usize) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(Ice { ring, ..default() });
      world.insert_resource(Rng::new(1));
      world.insert_resource(time);
      world.init_resource::<Shoal>();
      world.spawn(Penguin::default());

      world.run_system_once(Shoal::stock).unwrap();
      world.run_system_once(Shoal::flop).unwrap();

      assert_eq!(fish(&mut world).len(), expected);
    }

    case(2500, 0, 2);
    case(2000, 1, 2);
    case(2500, 1, 3);
  }

  #[test]
  fn flop_avoids_taken_tiles() {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(2500));

    world.insert_resource(Ice {
      ring: 1,
      tiles: [
        (Sea::START, Tile::Solid),
        (I16Vec2::new(14, 6), Tile::Solid),
        (I16Vec2::new(14, 10), Tile::Solid),
        (I16Vec2::new(3, 3), Tile::Cracked),
        (I16Vec2::new(10, 5), Tile::Solid),
      ]
      .into(),
      ..default()
    });

    world.insert_resource(Rng::new(1));
    world.insert_resource(time);
    world.init_resource::<Shoal>();
    world.spawn(Penguin::default());

    world.run_system_once(Shoal::stock).unwrap();
    world.run_system_once(Shoal::flop).unwrap();

    assert_eq!(
      fish(&mut world),
      [
        Vec3::new(0.0, -12.0, 3.0),
        Vec3::new(48.0, 0.0, 3.0),
        Vec3::new(48.0, 48.0, 3.0),
      ],
    );
  }

  #[test]
  fn sink() {
    let mut world = World::new();

    let mut ice = Ice::default();
    ice.tiles.remove(&I16Vec2::new(14, 10));

    world.insert_resource(ice);

    world.run_system_once(Shoal::stock).unwrap();
    world.run_system_once(Shoal::sink).unwrap();

    assert_eq!(
      (
        fish(&mut world),
        world.query::<&Lifetime>().iter(&world).count(),
        world
          .query::<&Spot>()
          .iter(&world)
          .map(|spot| spot.0)
          .collect::<Vec<&str>>(),
      ),
      (vec![Vec3::new(48.0, 0.0, 3.0)], 4, vec!["catch"]),
    );
  }
}
