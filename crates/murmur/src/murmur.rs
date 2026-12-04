use super::*;

pub(crate) struct Murmur;

impl Murmur {
  const TURN: f32 = 8.0;

  fn face(mut birds: Query<(&Body, &mut Sprite)>) {
    for (body, mut sprite) in &mut birds {
      let flip = body.velocity.x < 0.0;

      if body.velocity.x.abs() > Self::TURN && sprite.flip_x != flip {
        sprite.flip_x = flip;
      }
    }
  }

  pub(crate) fn populate(commands: &mut Commands, skin: &Skin) {
    for home in Starling::HOME {
      commands.spawn(Starling::bundle(skin, home));
    }

    for position in Stray::OPENING {
      commands.spawn(Stray::bundle(skin, position));
    }
  }

  fn reset(
    leader: Single<(&mut Body, &mut Transform), With<Leader>>,
    skin: Res<Skin>,
    transients: Query<Entity, With<Transient>>,
    mut clock: ResMut<Clock>,
    mut commands: Commands,
    mut round: ResMut<Round>,
    mut scatter: ResMut<Scatter>,
  ) {
    let (mut body, mut transform) = leader.into_inner();

    body.velocity = Vec2::ZERO;
    transform.translation = Vec2::ZERO.extend(transform.translation.z);
    *clock = Clock::default();
    *round = Round::default();
    *scatter = Scatter::default();

    for transient in &transients {
      commands.entity(transient).despawn();
    }

    Self::populate(&mut commands, &skin);
  }
}

impl Plugin for Murmur {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Clock>()
      .init_resource::<Round>()
      .init_resource::<Scatter>()
      .add_systems(Startup, Sky::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (
          (Scatter::recharge, Leader::steer, Starling::flock)
            .chain()
            .before(Motion),
          (
            Leader::confine,
            Stray::recruit,
            Stray::arrive,
            Omen::scramble,
            Omen::warn,
            Hawk::hunt,
            Round::tick,
            Round::judge,
          )
            .chain()
            .after(Motion),
        )
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          Gauge::sync,
          Hawk::loom.run_if(in_state(Phase::Playing)),
          Hud::sync,
          Self::face,
          Scatter::burst.run_if(in_state(Phase::Playing)),
          Sky::shade,
        ),
      );
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn drift(time: Res<Time>, mut bodies: Query<(&mut Body, &mut Transform)>) {
    let delta = time.delta_secs();

    for (mut body, mut transform) in &mut bodies {
      let velocity = (body.velocity + body.acceleration * delta)
        * (1.0 - body.drag * delta).max(0.0);

      body.velocity = velocity;
      transform.translation += (velocity * delta).extend(0.0);
    }
  }

  fn world() -> (World, Entity) {
    let mut world = World::new();

    world.insert_resource(Rng::new(1));
    world.init_resource::<Clock>();
    world.init_resource::<Controls>();
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Round>();
    world.init_resource::<Scatter>();
    world.init_resource::<Shake>();
    world.init_resource::<Skin>();
    world.init_resource::<Time>();

    let leader = world.spawn(Leader::bundle(&Skin::default())).id();

    (world, leader)
  }

  #[test]
  fn face() {
    #[track_caller]
    fn case(speed: f32, flipped: bool, expected: bool) {
      let mut world = World::new();

      let bird = world
        .spawn((
          Body {
            velocity: Vec2::new(speed, 0.0),
            ..default()
          },
          Sprite {
            flip_x: flipped,
            ..default()
          },
        ))
        .id();

      world.run_system_once(Murmur::face).unwrap();

      assert_eq!(world.get::<Sprite>(bird).unwrap().flip_x, expected);
    }

    case(-9.0, false, true);
    case(9.0, true, false);
    case(-7.0, false, false);
    case(7.0, true, true);
  }

  #[test]
  fn reset() {
    let (mut world, leader) = world();

    world.insert_resource(Round {
      elapsed: Duration::from_secs(9),
      recruits: 1,
      score: 30,
      sorties: 2,
    });

    world.resource_mut::<Clock>().raid = Clock::once(9.0);
    world.resource_mut::<Scatter>().cooldown.reset();

    world.spawn(Hawk);
    world.spawn(Omen::bundle(&Skin::default(), Vec2::ZERO));
    world.spawn(Starling);
    world.spawn(Stray);

    *world.get_mut::<Body>(leader).unwrap() = Body {
      velocity: Vec2::ONE,
      ..default()
    };

    *world.get_mut::<Transform>(leader).unwrap() =
      Transform::from_xyz(50.0, 60.0, 4.0);

    world.run_system_once(Murmur::reset).unwrap();

    let counts = (
      world.query::<&Transient>().iter(&world).count(),
      world.query::<&Starling>().iter(&world).count(),
      world.query::<&Stray>().iter(&world).count(),
    );

    assert_eq!(
      (
        world.get::<Transform>(leader).unwrap().translation,
        world.get::<Body>(leader).unwrap().velocity,
        *world.resource::<Round>(),
        world.resource::<Clock>().raid.duration().as_secs_f32(),
        world.resource::<Scatter>().pips(),
        counts,
      ),
      (
        Vec3::new(0.0, 0.0, 4.0),
        Vec2::ZERO,
        Round::default(),
        3.0,
        4,
        (14, 12, 2),
      ),
    );
  }

  #[test]
  fn session() {
    #[track_caller]
    fn case(
      controls: Controls,
      limit: u32,
      expected: (u32, i32, usize, u32, &str),
    ) {
      let (mut world, leader) = world();

      world.insert_resource(controls);

      world.run_system_once(Murmur::reset).unwrap();

      let mut schedule = Schedule::default();

      schedule.add_systems(
        (
          Scatter::recharge,
          Leader::steer,
          Starling::flock,
          drift,
          Leader::confine,
          Stray::recruit,
          Stray::arrive,
          Omen::scramble,
          Omen::warn,
          Hawk::hunt,
          Round::tick,
          Round::judge,
        )
          .chain(),
      );

      let mut ticks = 0;

      while ticks < limit
        && matches!(world.resource::<NextState<Phase>>(), NextState::Unchanged,)
      {
        world
          .resource_mut::<Time>()
          .advance_by(Duration::from_secs_f64(1.0 / 120.0));

        schedule.run(&mut world);

        ticks += 1;
      }

      assert_eq!(
        (
          ticks,
          world
            .get::<Transform>(leader)
            .unwrap()
            .translation
            .xy()
            .round()
            .as_ivec2()
            .x,
          world.query::<&Starling>().iter(&world).count(),
          world.resource::<Round>().recruits,
          world.resource::<Outcome>().0.as_str(),
        ),
        expected,
      );
    }

    case(
      Controls {
        axis: Vec2::X,
        ..default()
      },
      60,
      (60, 36, 12, 0, ""),
    );

    case(
      Controls {
        pointer: Some(Vec2::new(96.0, -48.0)),
        ..default()
      },
      300,
      (300, 95, 13, 1, ""),
    );

    case(Controls::default(), 720, (720, 0, 7, 0, ""));
    case(Controls::default(), u32::MAX, (2991, 0, 0, 0, "GAME OVER"));
  }
}
