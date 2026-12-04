use super::*;

#[derive(Resource)]
pub(crate) struct Scatter {
  pub(crate) bursts: u32,
  pub(crate) cooldown: Timer,
  pub(crate) loose: Timer,
}

impl Scatter {
  const COOLDOWN: f32 = 4.0;

  const LOOSE: f32 = 0.45;

  pub(crate) const PIPS: usize = 4;

  const SPEED: f32 = 170.0;

  const TWIST: f32 = 2.4;

  pub(crate) fn burst(
    controls: Res<Controls>,
    time: Res<Time<Virtual>>,
    mut commands: Commands,
    mut flock: Query<(&mut Body, &Transform), With<Starling>>,
    mut scatter: ResMut<Scatter>,
  ) {
    if !controls.tap || time.is_paused() || !scatter.cooldown.is_finished() {
      return;
    }

    let Some(center) = Starling::mean(
      flock
        .iter()
        .map(|(_, transform)| transform.translation.xy()),
    ) else {
      return;
    };

    scatter.bursts += 1;
    scatter.cooldown.reset();
    scatter.loose.reset();

    for (index, (mut body, transform)) in (0u16..).zip(&mut flock) {
      let outward = (transform.translation.xy() - center)
        .normalize_or(Vec2::from_angle(f32::from(index) * Self::TWIST));

      body.velocity += outward * Self::SPEED;
    }

    Burst::spawn(&mut commands, center, Ink::Bone, 8);

    commands.spawn(Sound::Jump);
  }

  pub(crate) fn pips(&self) -> usize {
    [0.25, 0.5, 0.75, 1.0]
      .into_iter()
      .filter(|threshold| self.cooldown.fraction() >= *threshold)
      .count()
  }

  pub(crate) fn recharge(time: Res<Time>, mut scatter: ResMut<Scatter>) {
    scatter.cooldown.tick(time.delta());
    scatter.loose.tick(time.delta());
  }
}

impl Default for Scatter {
  fn default() -> Self {
    let mut cooldown = Clock::once(Self::COOLDOWN);
    cooldown.tick(cooldown.duration());

    let mut loose = Clock::once(Self::LOOSE);
    loose.tick(loose.duration());

    Self {
      bursts: 0,
      cooldown,
      loose,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, engine::Lifetime};

  #[test]
  fn burst() {
    #[track_caller]
    fn case(
      tap: bool,
      paused: bool,
      ready: bool,
      flock: &[f32],
      expected: (Vec<Vec2>, bool, usize, u32),
      cues: &[Sound],
    ) {
      let mut world = World::new();

      let mut scatter = Scatter::default();

      if !ready {
        scatter.cooldown.reset();
      }

      let mut time = Time::<Virtual>::default();

      if paused {
        time.pause();
      }

      world.insert_resource(Controls { tap, ..default() });
      world.insert_resource(scatter);
      world.insert_resource(time);

      for x in flock {
        world.spawn((
          Starling,
          Body::default(),
          Transform::from_xyz(*x, 0.0, 0.0),
        ));
      }

      world.run_system_once(Scatter::burst).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      assert_eq!(
        (
          world
            .query_filtered::<&Body, With<Starling>>()
            .iter(&world)
            .map(|body| body.velocity)
            .collect::<Vec<Vec2>>(),
          world.resource::<Scatter>().loose.is_finished(),
          world.query::<&Lifetime>().iter(&world).count(),
          world.resource::<Scatter>().bursts,
        ),
        expected,
      );
    }

    let outward = vec![Vec2::new(-170.0, 0.0), Vec2::new(170.0, 0.0)];

    let still = vec![Vec2::ZERO, Vec2::ZERO];

    case(
      true,
      false,
      true,
      &[-10.0, 10.0],
      (outward, false, 8, 1),
      &[Sound::Jump],
    );
    case(
      true,
      false,
      true,
      &[3.0],
      (vec![Vec2::new(170.0, 0.0)], false, 8, 1),
      &[Sound::Jump],
    );
    case(true, false, true, &[], (vec![], true, 0, 0), &[]);
    case(
      false,
      false,
      true,
      &[-10.0, 10.0],
      (still.clone(), true, 0, 0),
      &[],
    );
    case(
      true,
      true,
      true,
      &[-10.0, 10.0],
      (still.clone(), true, 0, 0),
      &[],
    );
    case(true, false, false, &[-10.0, 10.0], (still, true, 0, 0), &[]);
  }

  #[test]
  fn recharge() {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(1000));

    let mut scatter = Scatter::default();
    scatter.cooldown.reset();
    scatter.loose.reset();

    world.insert_resource(scatter);
    world.insert_resource(time);

    world.run_system_once(Scatter::recharge).unwrap();

    let scatter = world.resource::<Scatter>();

    assert_eq!((scatter.pips(), scatter.loose.is_finished()), (1, true));
  }
}
