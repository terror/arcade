use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Nest {
  pub(crate) spawned: u16,
  pub(crate) timer: Timer,
}

impl Nest {
  const BERTH: f32 = 80.0;

  const CROWD: usize = 40;

  const HUSK: u16 = 6;

  const PACE: f32 = 3.0;

  const QUICKEN: f32 = 0.97;

  const RUSH: f32 = 0.65;

  const SCRIPT: [(f32, Vec2); 3] = [
    (1.0, Vec2::new(150.0, 0.0)),
    (3.0, Vec2::new(0.0, 96.0)),
    (3.0, Vec2::new(90.0, -96.0)),
  ];

  fn edge(rng: &mut Rng, kid: Vec2) -> Vec2 {
    let heading = Vec2::from_angle(rng.roll() * TAU);

    let point = heading * (Yard::EDGE / heading.abs()).min_element();

    if point.distance(kid) < Self::BERTH {
      -point
    } else {
      point
    }
  }

  fn gap(spawned: u16) -> f32 {
    Self::SCRIPT.get(usize::from(spawned)).map_or_else(
      || (Self::PACE * Self::QUICKEN.powi(i32::from(spawned))).max(Self::RUSH),
      |(delay, _)| *delay,
    )
  }

  fn once(spawned: u16) -> Timer {
    Timer::from_seconds(Self::gap(spawned), TimerMode::Once)
  }

  pub(crate) fn spawn(
    pests: Query<(), With<Pest>>,
    runner: Single<&Transform, With<Kid>>,
    skin: Res<Skin>,
    time: Res<Time>,
    mut commands: Commands,
    mut nest: ResMut<Nest>,
    mut rng: ResMut<Rng>,
  ) {
    if !nest.timer.tick(time.delta()).is_finished() {
      return;
    }

    let index = nest.spawned;

    nest.spawned = index.saturating_add(1);
    nest.timer = Self::once(nest.spawned);

    if pests.iter().count() >= Self::CROWD {
      return;
    }

    let scripted = Self::SCRIPT
      .get(usize::from(index))
      .map(|(_, point)| *point);

    let kind = if scripted.is_none() && index % Self::HUSK == Self::HUSK - 1 {
      Kind::Husk
    } else {
      Kind::Wasp
    };

    let point = scripted
      .unwrap_or_else(|| Self::edge(&mut rng, runner.translation.truncate()));

    commands.spawn(Pest::bundle(kind, point, &skin));
  }
}

impl Default for Nest {
  fn default() -> Self {
    Self {
      spawned: 0,
      timer: Self::once(0),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn edge() {
    #[track_caller]
    fn case(kid: Vec2, expected: Vec2) {
      assert_eq!(Nest::edge(&mut Rng::new(1), kid), expected);
    }

    case(Vec2::ZERO, Vec2::new(152.0, 0.058_291_28));
    case(Vec2::new(140.0, 0.0), Vec2::new(-152.0, -0.058_291_28));
  }

  #[test]
  fn gap() {
    #[track_caller]
    fn case(spawned: u16, expected: f32) {
      assert_eq!(Nest::gap(spawned), expected);
    }

    case(0, 1.0);
    case(1, 3.0);
    case(2, 3.0);
    case(3, 2.738_019_2);
    case(900, 0.65);
  }

  #[test]
  fn spawn() {
    #[track_caller]
    fn case(
      spawned: u16,
      crowd: usize,
      elapsed: u64,
      expected: (u16, f32, Vec<(Kind, Vec3)>),
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(Nest {
        spawned,
        timer: Nest::once(0),
      });

      world.insert_resource(Rng::new(1));
      world.insert_resource(time);
      world.init_resource::<Skin>();

      world.spawn((Kid::default(), Transform::default()));

      let crowd = (0..crowd)
        .map(|_| world.spawn(Pest::new(Kind::Husk)).id())
        .collect::<Vec<Entity>>();

      world.run_system_once(Nest::spawn).unwrap();

      let nest = world.resource::<Nest>();

      let state = (nest.spawned, nest.timer.duration().as_secs_f32());

      let pests = world
        .query::<(Entity, &Pest, &Transform)>()
        .iter(&world)
        .filter(|(entity, ..)| !crowd.contains(entity))
        .map(|(_, pest, transform)| (pest.kind, transform.translation))
        .collect::<Vec<(Kind, Vec3)>>();

      assert_eq!((state.0, state.1, pests), expected);
    }

    case(0, 0, 900, (0, 1.0, Vec::new()));
    case(
      0,
      0,
      1000,
      (1, 3.0, vec![(Kind::Wasp, Vec3::new(150.0, 0.0, 4.0))]),
    );
    case(
      2,
      0,
      1000,
      (
        3,
        2.738_019_2,
        vec![(Kind::Wasp, Vec3::new(90.0, -96.0, 4.0))],
      ),
    );
    case(
      4,
      0,
      1000,
      (
        5,
        2.576_202_4,
        vec![(Kind::Wasp, Vec3::new(152.0, 0.058_291_28, 4.0))],
      ),
    );
    case(
      5,
      0,
      1000,
      (
        6,
        2.498_916_4,
        vec![(Kind::Husk, Vec3::new(152.0, 0.058_291_28, 4.0))],
      ),
    );
    case(5, 40, 1000, (6, 2.498_916_4, Vec::new()));
  }
}
