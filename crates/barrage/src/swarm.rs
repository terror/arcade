use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Swarm {
  pub(crate) descent: f32,
  pub(crate) fuse: Timer,
  pub(crate) phase: f32,
}

impl Swarm {
  const AMPLITUDE: f32 = 56.0;

  const FALL: f32 = 3.0;

  const FLAP: f32 = 0.4;

  const FUSE: f32 = 1.1;

  const HASTE: f32 = 1.5;

  const QUICKEN: f32 = 0.08;

  const RATE: f32 = 0.8;

  const RUSH: f32 = 0.45;

  const STAGGER: f32 = 0.7;

  const SURGE: f32 = 0.1;

  pub(crate) fn advance(
    bombs: Query<Entity, With<Bomb>>,
    drones: Query<(), With<Drone>>,
    skin: Res<Skin>,
    mut commands: Commands,
    mut progress: ResMut<Progress>,
    mut swarm: ResMut<Swarm>,
  ) {
    if !drones.is_empty() {
      return;
    }

    progress.wave = progress.wave.saturating_add(1);

    *swarm = Self::new(*progress);

    for bomb in &bombs {
      commands.entity(bomb).despawn();
    }

    commands.spawn(Sound::Fanfare);

    Self::spawn(&mut commands, &skin);
  }

  pub(crate) fn bomb(
    drones: Query<&Transform, With<Drone>>,
    ship: Single<&Transform, With<Ship>>,
    skin: Res<Skin>,
    time: Res<Time>,
    mut commands: Commands,
    mut swarm: ResMut<Swarm>,
  ) {
    if !swarm.fuse.tick(time.delta()).just_finished() {
      return;
    }

    let target = ship.translation.x;

    let bomber =
      drones
        .iter()
        .map(|drone| drone.translation.xy())
        .min_by(|a, b| {
          (a.x - target)
            .abs()
            .total_cmp(&(b.x - target).abs())
            .then(a.y.total_cmp(&b.y))
        });

    if let Some(bomber) = bomber {
      let mut bomb = commands.spawn((
        Bomb,
        Sprite::from_image(skin.bomb.clone()),
        Transform::from_translation(
          (bomber - Vec2::Y * Drone::SIZE.y).extend(2.0),
        ),
      ));

      if (bomber.x - target).abs() < Bomb::reach().x {
        bomb.insert(Spot("bomb"));
      }

      commands.spawn(Sound::Slide);
    }
  }

  pub(crate) fn march(
    progress: Res<Progress>,
    time: Res<Time>,
    mut drones: Query<(&Drone, &mut Transform)>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
    mut swarm: ResMut<Swarm>,
  ) {
    let stage = progress.stage();

    swarm.descent += (Self::FALL + Self::HASTE * stage) * time.delta_secs();
    swarm.phase += (Self::RATE + Self::SURGE * stage) * time.delta_secs();

    let deck = f32::from(Ship::Y) + f32::midpoint(Ship::SIZE.y, Drone::SIZE.y);

    let mut landed = false;

    for (drone, mut transform) in &mut drones {
      let position = swarm.position(*drone);
      transform.translation = position.extend(transform.translation.z);
      landed |= position.y <= deck;
    }

    if landed {
      outcome.0 = "GAME OVER".into();
      next.set(Phase::Over);
    }
  }

  pub(crate) fn new(progress: Progress) -> Self {
    Self {
      descent: 0.0,
      fuse: Timer::from_seconds(
        (Self::FUSE - Self::QUICKEN * progress.stage()).max(Self::RUSH),
        TimerMode::Repeating,
      ),
      phase: 0.0,
    }
  }

  pub(crate) fn position(&self, drone: Drone) -> Vec2 {
    drone.home().as_vec2()
      + Vec2::new(
        Self::AMPLITUDE
          * (self.phase + Self::STAGGER * f32::from(drone.row)).sin(),
        -self.descent,
      )
  }

  pub(crate) fn spawn(commands: &mut Commands, skin: &Skin) {
    let swarm = Self::default();

    for drone in Drone::all() {
      let frames = skin.frames(drone.kind());

      commands.spawn((
        drone,
        Spot("drone"),
        Sprite::from_image(frames.first().cloned().unwrap_or_default()),
        Animation::new(frames, Self::FLAP),
        Transform::from_translation(swarm.position(drone).extend(1.0)),
      ));
    }
  }
}

impl Default for Swarm {
  fn default() -> Self {
    Self::new(Progress::default())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn world(elapsed: u64) -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(elapsed));

    world.insert_resource(time);
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Progress>();
    world.init_resource::<Skin>();
    world.init_resource::<Swarm>();

    world
  }

  #[test]
  fn advance() {
    #[track_caller]
    fn case(drones: usize, expected: (u8, usize, usize, f32, Vec<Sound>)) {
      let mut world = world(0);

      world.spawn(Bomb);

      for _ in 0..drones {
        world.spawn(Drone { column: 0, row: 0 });
      }

      world.run_system_once(Swarm::advance).unwrap();

      assert_eq!(
        (
          world.resource::<Progress>().wave,
          world.query::<&Drone>().iter(&world).count(),
          world.query::<&Bomb>().iter(&world).count(),
          world.resource::<Swarm>().fuse.duration().as_secs_f32(),
          world
            .query::<&Sound>()
            .iter(&world)
            .copied()
            .collect::<Vec<Sound>>(),
        ),
        expected,
      );
    }

    case(1, (1, 1, 1, 1.1, Vec::new()));
    case(0, (2, 32, 0, 1.02, vec![Sound::Fanfare]));
  }

  #[test]
  fn bomb() {
    #[track_caller]
    fn case(
      elapsed: u64,
      ship: f32,
      expected: (Vec<(Vec3, bool)>, Vec<Sound>),
    ) {
      let mut world = world(elapsed);

      world.spawn((Ship, Transform::from_xyz(ship, -90.0, 2.0)));

      for (x, y) in [(0.0, 20.0), (26.0, 50.0), (26.0, 34.0), (52.0, 34.0)] {
        world
          .spawn((Drone { column: 0, row: 0 }, Transform::from_xyz(x, y, 1.0)));
      }

      world.run_system_once(Swarm::bomb).unwrap();

      assert_eq!(
        (
          world
            .query_filtered::<(&Transform, Has<Spot>), With<Bomb>>()
            .iter(&world)
            .map(|(transform, aimed)| (transform.translation, aimed))
            .collect::<Vec<(Vec3, bool)>>(),
          world
            .query::<&Sound>()
            .iter(&world)
            .copied()
            .collect::<Vec<Sound>>(),
        ),
        expected,
      );
    }

    case(1000, 20.0, (Vec::new(), Vec::new()));

    case(
      1200,
      20.0,
      (vec![(Vec3::new(26.0, 26.0, 2.0), true)], vec![Sound::Slide]),
    );

    case(
      1200,
      16.0,
      (
        vec![(Vec3::new(26.0, 26.0, 2.0), false)],
        vec![Sound::Slide],
      ),
    );
  }

  #[test]
  fn march() {
    #[track_caller]
    fn case(wave: u8, descent: f32, expected: (f32, f32, &str, bool)) {
      let mut world = world(1000);

      let drone = Drone { column: 0, row: 3 };

      world.insert_resource(Progress { wave, ..default() });

      world.insert_resource(Swarm {
        descent,
        ..default()
      });

      let entity = world
        .spawn((drone, Transform::from_xyz(0.0, 0.0, 1.0)))
        .id();

      world.run_system_once(Swarm::march).unwrap();

      let swarm = world.resource::<Swarm>();

      assert_eq!(
        world.get::<Transform>(entity).unwrap().translation,
        swarm.position(drone).extend(1.0),
      );

      assert_eq!(
        (
          swarm.descent,
          swarm.phase,
          world.resource::<Outcome>().0.as_str(),
          matches!(
            world.resource::<NextState<Phase>>(),
            NextState::Pending(Phase::Over),
          ),
        ),
        expected,
      );
    }

    case(1, 0.0, (3.0, 0.8, "", false));
    case(3, 0.0, (6.0, 1.0, "", false));
    case(1, 113.0, (116.0, 0.8, "", false));
    case(1, 114.0, (117.0, 0.8, "GAME OVER", true));
  }

  #[test]
  fn position() {
    #[track_caller]
    fn case(descent: f32, drone: Drone, expected: Vec2) {
      assert_eq!(
        Swarm {
          descent,
          ..default()
        }
        .position(drone),
        expected,
      );
    }

    case(0.0, Drone { column: 0, row: 0 }, Vec2::new(-91.0, 84.0));
    case(10.0, Drone { column: 7, row: 0 }, Vec2::new(91.0, 74.0));

    case(
      0.0,
      Drone { column: 0, row: 1 },
      Vec2::new(-91.0 + 56.0 * 0.7_f32.sin(), 68.0),
    );
  }
}
