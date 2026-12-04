use super::*;

#[derive(Clone, Debug, PartialEq, Resource)]
pub(crate) struct Round {
  pub(crate) cheer: Timer,
  pub(crate) dealt: bool,
  pub(crate) dusk: Timer,
  pub(crate) fails: u8,
  pub(crate) number: u8,
  pub(crate) penned: u8,
  pub(crate) score: u32,
  pub(crate) wolf: Timer,
}

impl Round {
  const BONUS: u32 = 5;

  const CHEER: f32 = 0.8;

  const FLOCK: u8 = 12;

  const JOLT: f32 = 3.0;

  const LIMIT: u8 = 3;

  pub(crate) const POINTS: u32 = 10;

  pub(crate) fn deal(
    dog: Single<(&mut Transform, &mut Gait), With<Dog>>,
    skin: Res<Skin>,
    transients: Query<Entity, With<Transient>>,
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut round: ResMut<Round>,
  ) {
    if round.dealt {
      return;
    }

    round.dealt = true;

    for transient in &transients {
      commands.entity(transient).despawn();
    }

    let (mut transform, mut gait) = dog.into_inner();

    transform.translation = Dog::HOME.extend(transform.translation.z);
    gait.left = false;
    gait.stride = 0.0;

    for (index, (kind, spot)) in (0_u8..).zip(round.flock(&mut rng)) {
      commands.spawn(Sheep::bundle(
        kind,
        spot,
        1.0 + 0.4 * f32::from(index),
        &skin,
      ));
    }
  }

  fn flock(&self, rng: &mut Rng) -> Vec<(Kind, Vec2)> {
    match self.number {
      0 | 1 => vec![(Kind::Ewe, Vec2::new(-40.0, 0.0))],
      2 => vec![
        (Kind::Ewe, Vec2::new(-30.0, 30.0)),
        (Kind::Ewe, Vec2::new(-10.0, -30.0)),
      ],
      number => iter::repeat_n(Kind::Ewe, usize::from(number.min(Self::FLOCK)))
        .chain([Kind::Goat])
        .map(|kind| {
          (
            kind,
            Vec2::new(rng.roll() * 160.0 - 110.0, rng.roll() * 150.0 - 75.0),
          )
        })
        .collect(),
    }
  }

  pub(crate) fn judge(
    sheep: Query<&Sheep>,
    time: Res<Time>,
    mut commands: Commands,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
    mut round: ResMut<Round>,
    mut shake: ResMut<Shake>,
  ) {
    if !round.dealt || round.fails >= Self::LIMIT {
      return;
    }

    if sheep.iter().all(|sheep| !sheep.mood.loose()) {
      if round.cheer.tick(time.delta()).is_finished() {
        let bonus = Self::BONUS
          * u32::try_from(round.dusk.remaining().as_secs()).unwrap_or(u32::MAX);

        *round = Self {
          fails: round.fails,
          score: round.score.saturating_add(bonus),
          ..Self::new(round.number.saturating_add(1))
        };

        commands.spawn(Sound::Fanfare);
      }

      return;
    }

    if !round.dusk.tick(time.delta()).is_finished() {
      return;
    }

    round.fails = round.fails.saturating_add(1);

    commands.spawn(Sound::Hurt);

    if round.fails >= Self::LIMIT {
      outcome.0 = "NIGHTFALL".into();
      next.set(Phase::Over);
    } else {
      shake.jolt(Self::JOLT);

      *round = Self {
        fails: round.fails,
        score: round.score,
        ..Self::new(round.number)
      };
    }
  }

  fn lull(number: u8) -> f32 {
    (9.0 - f32::from(number.saturating_sub(5))).max(4.0)
  }

  pub(crate) fn new(number: u8) -> Self {
    Self {
      cheer: Timer::from_seconds(Self::CHEER, TimerMode::Once),
      dealt: false,
      dusk: Timer::from_seconds(Self::span(number), TimerMode::Once),
      fails: 0,
      number,
      penned: 0,
      score: 0,
      wolf: Timer::from_seconds(Self::lull(number), TimerMode::Once),
    }
  }

  pub(crate) fn running(&self) -> bool {
    self.dealt && self.cheer.elapsed().is_zero()
  }

  fn span(number: u8) -> f32 {
    (12.0 + 6.0 * f32::from(number.saturating_sub(1))).min(42.0)
  }

  pub(crate) fn sulkiness(number: u8) -> f32 {
    f32::from(number.saturating_add(3)).min(12.0) / 64.0
  }
}

impl Default for Round {
  fn default() -> Self {
    Self::new(1)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn deal() {
    #[track_caller]
    fn case(number: u8, dealt: bool, expected: (Vec3, usize, Vec<(f32, f32)>)) {
      let mut world = World::new();

      world.insert_resource(Rng::new(0));
      world.insert_resource(Round {
        dealt,
        ..Round::new(number)
      });
      world.init_resource::<Skin>();

      let dog = world
        .spawn((
          Dog::default(),
          Gait {
            left: true,
            stride: 7.0,
            ..default()
          },
          Transform::from_xyz(50.0, 60.0, 3.0),
        ))
        .id();

      world.spawn(Transient);

      world.run_system_once(Round::deal).unwrap();

      let mut spots = world
        .query_filtered::<&Transform, With<Sheep>>()
        .iter(&world)
        .map(|transform| (transform.translation.x, transform.translation.y))
        .collect::<Vec<(f32, f32)>>();

      spots.sort_by(|a, b| a.0.total_cmp(&b.0));

      assert_eq!(
        (
          world.get::<Transform>(dog).unwrap().translation,
          world.query::<&Transient>().iter(&world).count(),
          spots,
        ),
        expected,
      );
    }

    case(1, true, (Vec3::new(50.0, 60.0, 3.0), 1, vec![]));
    case(
      1,
      false,
      (Vec3::new(-120.0, 0.0, 3.0), 1, vec![(-40.0, 0.0)]),
    );

    case(
      2,
      false,
      (
        Vec3::new(-120.0, 0.0, 3.0),
        2,
        vec![(-30.0, 30.0), (-10.0, -30.0)],
      ),
    );
  }

  #[test]
  fn flock() {
    #[track_caller]
    fn case(number: u8, expected: (usize, usize)) {
      let flock = Round::new(number).flock(&mut Rng::new(0));

      let count =
        |kind| flock.iter().filter(|(other, _)| *other == kind).count();

      assert_eq!(
        (
          count(Kind::Ewe),
          count(Kind::Goat),
          flock.iter().all(|(_, spot)| {
            spot.x >= -110.0 && spot.x < 50.0 && spot.y.abs() <= 75.0
          }),
        ),
        (expected.0, expected.1, true),
      );
    }

    case(0, (1, 0));
    case(2, (2, 0));
    case(3, (3, 1));
    case(40, (12, 1));
  }

  #[test]
  fn judge() {
    #[track_caller]
    fn case(
      round: Round,
      mood: Mood,
      elapsed: u64,
      expected: ((bool, u8, u8, u32), &str, bool, &[Sound]),
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(round);
      world.insert_resource(time);
      world.init_resource::<NextState<Phase>>();
      world.init_resource::<Outcome>();
      world.init_resource::<Shake>();

      world.spawn(Sheep {
        mood,
        ..Sheep::new(Kind::Ewe, 9.0)
      });

      world.run_system_once(Round::judge).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let round = world.resource::<Round>();

      assert_eq!(
        (
          (round.dealt, round.fails, round.number, round.score),
          world.resource::<Outcome>().0.as_str(),
          matches!(
            world.resource::<NextState<Phase>>(),
            NextState::Pending(Phase::Over),
          ),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    let round = |fails| Round {
      dealt: true,
      fails,
      number: 4,
      score: 30,
      ..default()
    };

    case(
      Round {
        dealt: false,
        ..round(0)
      },
      Mood::Grazing,
      13_000,
      ((false, 0, 4, 30), "", false, &[]),
    );

    case(
      round(0),
      Mood::Grazing,
      500,
      ((true, 0, 4, 30), "", false, &[]),
    );

    case(
      round(0),
      Mood::Carried,
      500,
      ((true, 0, 4, 30), "", false, &[]),
    );

    case(
      round(0),
      Mood::Penned(0),
      500,
      ((true, 0, 4, 30), "", false, &[]),
    );

    case(
      round(1),
      Mood::Penned(0),
      900,
      ((false, 1, 5, 90), "", false, &[Sound::Fanfare]),
    );

    case(
      round(1),
      Mood::Sulking,
      13_000,
      ((false, 2, 4, 30), "", false, &[Sound::Hurt]),
    );

    case(
      round(2),
      Mood::Grazing,
      13_000,
      ((true, 3, 4, 30), "NIGHTFALL", true, &[Sound::Hurt]),
    );

    case(
      round(3),
      Mood::Grazing,
      13_000,
      ((true, 3, 4, 30), "", false, &[]),
    );
  }

  #[test]
  fn pacing() {
    #[track_caller]
    fn case(number: u8, expected: (f32, f32, f32)) {
      let round = Round::new(number);

      assert_eq!(
        (
          round.dusk.duration().as_secs_f32(),
          round.wolf.duration().as_secs_f32(),
          Round::sulkiness(number),
        ),
        expected,
      );
    }

    case(1, (12.0, 9.0, 0.0625));
    case(2, (18.0, 9.0, 0.078_125));
    case(7, (42.0, 7.0, 0.156_25));
    case(99, (42.0, 4.0, 0.1875));
  }

  #[test]
  fn running() {
    #[track_caller]
    fn case(dealt: bool, cheered: u64, expected: bool) {
      let mut round = Round { dealt, ..default() };

      round.cheer.tick(Duration::from_millis(cheered));

      assert_eq!(round.running(), expected);
    }

    case(false, 0, false);
    case(true, 0, true);
    case(true, 100, false);
  }
}
