use super::*;

#[derive(Clone, Copy, Component, Debug, Default, PartialEq)]
#[require(Transform)]
pub(crate) struct Flier {
  pub(crate) angle: f32,
  pub(crate) grip: Grip,
  pub(crate) latch: Option<Entity>,
  pub(crate) origin: Option<Entity>,
  pub(crate) radius: f32,
  pub(crate) spin: f32,
  pub(crate) velocity: Vec2,
}

impl Flier {
  pub(crate) const AIM: f32 = 24.0;

  const CORE: f32 = 8.0;

  pub(crate) const FLAP: f32 = 0.12;

  const FLOOR: f32 = -104.0;

  const GRAVITY: f32 = 100.0;

  const JOLT: f32 = 5.0;

  const LEAD: f32 = 1.0;

  const LIMIT: f32 = 148.0;

  pub(crate) const ORBIT: f32 = 28.0;

  const PULL: f32 = 40.0;

  const SPEED: f32 = 120.0;

  pub(crate) fn ahead(self, position: Vec2) -> Vec2 {
    position
      + self.velocity * Self::LEAD
      + Vec2::NEG_Y * Self::GRAVITY * Self::LEAD.powi(2) / 2.0
  }

  fn attach(&mut self, lantern: Entity, offset: Vec2) {
    self.angle = offset.to_angle();
    self.latch = Some(lantern);
    self.origin = Some(lantern);
    self.radius = offset.length();

    self.spin = if offset.perp_dot(self.velocity) < 0.0 {
      -1.0
    } else {
      1.0
    };
  }

  pub(crate) fn fly(
    flier: Single<(&mut Flier, &mut Transform)>,
    time: Res<Time>,
    mut commands: Commands,
    mut lanterns: Query<(&mut Lantern, &Transform), Without<Flier>>,
  ) {
    let delta = time.delta_secs();

    let (mut flier, mut transform) = flier.into_inner();

    let anchor = flier
      .latch
      .and_then(|lantern| lanterns.get_mut(lantern).ok());

    let position = if let Some((mut lantern, center)) = anchor {
      lantern.burn(delta);

      if !lantern.lit() {
        flier.latch = None;
        commands.spawn(Sound::Slide);
      }

      flier.orbit(center.translation.xy(), delta)
    } else {
      flier.latch = None;
      flier.glide(&mut commands, transform.translation.xy(), delta)
    };

    transform.translation = position.extend(transform.translation.z);
  }

  fn glide(
    &mut self,
    commands: &mut Commands,
    position: Vec2,
    delta: f32,
  ) -> Vec2 {
    self.velocity.y -= Self::GRAVITY * delta;

    let position = position + self.velocity * delta;

    if position.x.abs() > Self::LIMIT {
      self.velocity.x = -self.velocity.x.abs() * position.x.signum();
      commands.spawn(Sound::Bounce);
    }

    Vec2::new(position.x.clamp(-Self::LIMIT, Self::LIMIT), position.y)
  }

  pub(crate) fn grip(
    controls: Res<Controls>,
    flier: Single<(&mut Flier, &Transform)>,
    lanterns: Query<(Entity, &Lantern, &Transform)>,
    time: Res<Time<Virtual>>,
    mut climb: ResMut<Climb>,
    mut commands: Commands,
  ) {
    if time.is_paused() {
      return;
    }

    let (mut flier, transform) = flier.into_inner();

    if flier.grip.released(controls.held, controls.tap)
      && flier.latch.take().is_some()
    {
      climb.flights += 1;
      commands.spawn(Sound::Jump);
    }

    flier.grip = flier.grip.next(controls.held, controls.tap);

    if flier.grip != Grip::Held || flier.latch.is_some() {
      return;
    }

    let nearest = Self::nearest(lanterns.iter(), transform.translation.xy());

    if let Some((lantern, offset)) = nearest {
      if flier.origin != Some(lantern) {
        climb.hops += 1;
      }

      flier.attach(lantern, offset);
      commands.spawn(Sound::Blip);
    }
  }

  pub(crate) fn judge(
    flier: Single<(&Flier, &Transform)>,
    lanterns: Query<&Lantern>,
    mut commands: Commands,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
    mut shake: ResMut<Shake>,
  ) {
    let (flier, transform) = *flier;

    let zapped = flier
      .latch
      .and_then(|lantern| lanterns.get(lantern).ok())
      .is_some_and(|lantern| lantern.kind == Kind::Zapper);

    let verdict = if zapped {
      Burst::spawn(&mut commands, transform.translation.xy(), Ink::Aqua, 12);
      shake.jolt(Self::JOLT);
      commands.spawn(Sound::Zap);
      "ZAPPED"
    } else if flier.latch.is_none() && transform.translation.y < Self::FLOOR {
      "GAME OVER"
    } else {
      return;
    };

    outcome.0 = verdict.into();
    next.set(Phase::Over);
  }

  pub(crate) fn nearest<'a>(
    lanterns: impl Iterator<Item = (Entity, &'a Lantern, &'a Transform)>,
    position: Vec2,
  ) -> Option<(Entity, Vec2)> {
    lanterns
      .filter(|(_, lantern, _)| lantern.lit())
      .map(|(lantern, _, center)| (lantern, position - center.translation.xy()))
      .filter(|(_, offset)| offset.length() <= Lantern::REACH)
      .min_by(|a, b| a.1.length().total_cmp(&b.1.length()))
  }

  fn orbit(&mut self, center: Vec2, delta: f32) -> Vec2 {
    self.radius =
      approach(self.radius, Self::ORBIT, Self::PULL * delta, Lantern::REACH);

    self.angle += self.spin * Self::SPEED / self.radius.max(Self::CORE) * delta;

    let arm = Vec2::from_angle(self.angle);

    self.velocity = arm.perp() * self.spin * Self::SPEED;

    center + arm * self.radius
  }

  pub(crate) fn perch(home: Entity) -> Self {
    Self {
      latch: Some(home),
      origin: Some(home),
      radius: Self::ORBIT,
      spin: 1.0,
      velocity: Vec2::Y * Self::SPEED,
      ..default()
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn lamp(world: &mut World, kind: Kind, fuel: f32, x: f32) -> Entity {
    world
      .spawn((
        Lantern {
          drift: 0.0,
          fuel,
          kind,
        },
        Transform::from_xyz(x, 0.0, 1.0),
      ))
      .id()
  }

  fn sounds(world: &mut World) -> Vec<Sound> {
    world.query::<&Sound>().iter(world).copied().collect()
  }

  fn world() -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(100));

    world.insert_resource(time);
    world.init_resource::<Climb>();
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Shake>();
    world.init_resource::<Time<Virtual>>();

    world
  }

  #[test]
  fn fly_latched() {
    #[track_caller]
    fn case(fuel: f32, expected: (bool, f32), cues: &[Sound]) {
      let mut world = world();

      let home = lamp(&mut world, Kind::Lamp, fuel, 10.0);

      let flier = world.spawn(Flier::perch(home)).id();

      world.run_system_once(Flier::fly).unwrap();

      assert_eq!(sounds(&mut world), cues);

      let state = world.get::<Flier>(flier).unwrap();

      assert_eq!(
        (
          (
            state.latch == Some(home),
            world.get::<Lantern>(home).unwrap().fuel,
          ),
          state.velocity,
          world.get::<Transform>(flier).unwrap().translation,
        ),
        (
          expected,
          Vec2::new(-49.868_626, 109.147_24),
          Vec3::new(35.467_69, 11.636_012, 0.0),
        ),
      );
    }

    case(1.0, (true, 0.9), &[]);
    case(0.05, (false, 0.0), &[Sound::Slide]);
  }

  #[test]
  fn fly_loose() {
    #[track_caller]
    fn case(x: f32, expected: (Vec2, Vec3), cues: &[Sound]) {
      let mut world = world();

      let gone = world.spawn_empty().id();

      let flier = world
        .spawn((
          Flier {
            latch: Some(gone),
            velocity: Vec2::new(50.0, 20.0),
            ..default()
          },
          Transform::from_xyz(x, 0.0, 3.0),
        ))
        .id();

      world.run_system_once(Flier::fly).unwrap();

      assert_eq!(sounds(&mut world), cues);

      let state = world.get::<Flier>(flier).unwrap();

      assert_eq!(
        (
          state.velocity,
          world.get::<Transform>(flier).unwrap().translation,
        ),
        expected,
      );

      assert_eq!(state.latch, None);
    }

    case(0.0, (Vec2::new(50.0, 10.0), Vec3::new(5.0, 1.0, 3.0)), &[]);
    case(
      146.0,
      (Vec2::new(-50.0, 10.0), Vec3::new(148.0, 1.0, 3.0)),
      &[Sound::Bounce],
    );
  }

  #[test]
  fn grip() {
    #[track_caller]
    fn case(
      controls: Controls,
      grip: Grip,
      latched: bool,
      paused: bool,
      expected: (Grip, Option<usize>, u32),
      cues: &[Sound],
    ) {
      let mut world = world();

      let lanterns = [
        lamp(&mut world, Kind::Lamp, 3.0, 30.0),
        lamp(&mut world, Kind::Lamp, 0.0, 5.0),
        lamp(&mut world, Kind::Zapper, 0.0, -20.0),
        lamp(&mut world, Kind::Lamp, 3.0, 60.0),
      ];

      if paused {
        world.resource_mut::<Time<Virtual>>().pause();
      }

      world.insert_resource(controls);

      let flier = world
        .spawn(Flier {
          grip,
          latch: latched.then_some(lanterns[3]),
          ..default()
        })
        .id();

      world.run_system_once(Flier::grip).unwrap();

      assert_eq!(sounds(&mut world), cues);

      let state = world.get::<Flier>(flier).unwrap();

      assert_eq!(
        (
          state.grip,
          lanterns
            .iter()
            .position(|lantern| state.latch == Some(*lantern)),
          world.resource::<Climb>().flights,
        ),
        expected,
      );
    }

    let hold = || Controls {
      held: true,
      ..default()
    };

    let tap = |held| Controls {
      held,
      tap: true,
      ..default()
    };

    case(
      Controls::default(),
      Grip::Stale,
      true,
      false,
      (Grip::Open, Some(3), 0),
      &[],
    );
    case(
      hold(),
      Grip::Stale,
      true,
      false,
      (Grip::Stale, Some(3), 0),
      &[],
    );
    case(
      hold(),
      Grip::Open,
      true,
      false,
      (Grip::Held, Some(3), 0),
      &[],
    );
    case(
      tap(true),
      Grip::Stale,
      true,
      false,
      (Grip::Held, Some(3), 0),
      &[],
    );
    case(
      Controls::default(),
      Grip::Held,
      true,
      false,
      (Grip::Open, None, 1),
      &[Sound::Jump],
    );
    case(
      Controls::default(),
      Grip::Held,
      true,
      true,
      (Grip::Held, Some(3), 0),
      &[],
    );
    case(
      tap(false),
      Grip::Open,
      true,
      false,
      (Grip::Open, None, 1),
      &[Sound::Jump],
    );
    case(
      Controls::default(),
      Grip::Held,
      false,
      false,
      (Grip::Open, None, 0),
      &[],
    );
    case(
      hold(),
      Grip::Open,
      false,
      false,
      (Grip::Held, Some(2), 0),
      &[Sound::Blip],
    );
    case(
      hold(),
      Grip::Stale,
      false,
      false,
      (Grip::Stale, None, 0),
      &[],
    );
  }

  #[test]
  fn grip_spin() {
    #[track_caller]
    fn case(velocity: Vec2, origin: bool, expected: (f32, f32, f32, u32)) {
      let mut world = world();

      let home = lamp(&mut world, Kind::Lamp, 3.0, -30.0);

      world.insert_resource(Controls {
        held: true,
        ..default()
      });

      let flier = world
        .spawn(Flier {
          grip: Grip::Open,
          origin: origin.then_some(home),
          velocity,
          ..default()
        })
        .id();

      world.run_system_once(Flier::grip).unwrap();

      let state = world.get::<Flier>(flier).unwrap();

      assert_eq!(
        (
          state.angle,
          state.origin,
          state.radius,
          state.spin,
          world.resource::<Climb>().hops,
        ),
        (expected.0, Some(home), expected.1, expected.2, expected.3),
      );
    }

    case(Vec2::Y, false, (0.0, 30.0, 1.0, 1));
    case(Vec2::NEG_Y, true, (0.0, 30.0, -1.0, 0));
  }

  #[test]
  fn judge() {
    #[track_caller]
    fn case(
      latch: Option<Kind>,
      y: f32,
      expected: (&str, bool, usize),
      cues: &[Sound],
    ) {
      let mut world = world();

      let latch = latch.map(|kind| lamp(&mut world, kind, 3.0, 0.0));

      world.spawn((
        Flier { latch, ..default() },
        Transform::from_xyz(0.0, y, 3.0),
      ));

      world.run_system_once(Flier::judge).unwrap();

      assert_eq!(sounds(&mut world), cues);

      let sparks = world.query::<&engine::Lifetime>().iter(&world).count();

      assert_eq!(
        (
          world.resource::<Outcome>().0.as_str(),
          matches!(
            world.resource::<NextState<Phase>>(),
            NextState::Pending(Phase::Over),
          ),
          sparks,
        ),
        expected,
      );
    }

    case(None, -100.0, ("", false, 0), &[]);
    case(None, -105.0, ("GAME OVER", true, 0), &[]);
    case(Some(Kind::Lamp), -105.0, ("", false, 0), &[]);
    case(Some(Kind::Zapper), 0.0, ("ZAPPED", true, 12), &[Sound::Zap]);
  }
}
