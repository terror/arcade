use super::*;

pub(crate) struct Teeter;

impl Teeter {
  fn reset(
    transients: Query<Entity, With<Transient>>,
    waiter: Single<(&mut Waiter, &mut Transform)>,
    mut commands: Commands,
    mut kitchen: ResMut<Kitchen>,
    mut score: ResMut<Score>,
    mut tower: ResMut<Tower>,
  ) {
    let (mut waiter, mut transform) = waiter.into_inner();

    transform.translation.x = 0.0;
    *waiter = Waiter::default();
    *kitchen = Kitchen::default();
    *score = Score::default();
    *tower = Tower::default();

    for transient in &transients {
      commands.entity(transient).despawn();
    }
  }
}

impl Plugin for Teeter {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Kitchen>()
      .init_resource::<Score>()
      .init_resource::<Tower>()
      .add_systems(Startup, Cafe::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (
          Waiter::ride,
          Tower::sway,
          Kitchen::lob,
          Dish::fall,
          Tower::topple,
          Tower::judge,
        )
          .chain()
          .after(Motion)
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(Update, (Crown::follow, Hud::sync, Tower::draw));
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn motion(time: Res<Time>, mut bodies: Query<(&mut Body, &mut Transform)>) {
    for (mut body, mut transform) in &mut bodies {
      let velocity = body.velocity + body.acceleration * time.delta_secs();
      body.velocity = velocity;
      transform.translation += (velocity * time.delta_secs()).extend(0.0);
    }
  }

  fn play(controls: Controls, steps: u32) -> (World, u32) {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_secs_f64(1.0 / 120.0));

    world.insert_resource(controls);
    world.insert_resource(time);
    world.insert_resource(Rng::new(1));
    world.init_resource::<Kitchen>();
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Score>();
    world.init_resource::<Shake>();
    world.init_resource::<Skin>();
    world.init_resource::<Status>();
    world.init_resource::<Tower>();

    world.spawn((Waiter::default(), Transform::from_xyz(0.0, Waiter::Y, 2.0)));

    let mut step = 0;

    while step < steps
      && !matches!(
        world.resource::<NextState<Phase>>(),
        NextState::Pending(Phase::Over),
      )
    {
      world.run_system_once(motion).unwrap();
      world.run_system_once(Waiter::ride).unwrap();
      world.run_system_once(Tower::sway).unwrap();
      world.run_system_once(Kitchen::lob).unwrap();
      world.run_system_once(Dish::fall).unwrap();
      world.run_system_once(Tower::topple).unwrap();
      world.run_system_once(Tower::judge).unwrap();
      step += 1;
    }

    world.run_system_once(Hud::sync).unwrap();

    (world, step)
  }

  #[test]
  fn reset() {
    let mut world = World::new();

    world.insert_resource(Kitchen {
      lobbed: 9,
      ..default()
    });

    world.insert_resource(Score(30));

    world.insert_resource(Tower {
      dishes: Vec::new(),
      lean: 1.2,
      saves: 4,
      spill: Some(Timer::default()),
      spin: 2.0,
    });

    world.spawn(Dish(Kind::Cat));

    let waiter = world
      .spawn((
        Waiter {
          shove: 1.0,
          speed: 50.0,
        },
        Transform::from_xyz(50.0, Waiter::Y, 2.0),
      ))
      .id();

    world.run_system_once(Teeter::reset).unwrap();

    let transients = world.query::<&Transient>().iter(&world).count();

    assert_eq!(
      (
        world.get::<Transform>(waiter).unwrap().translation.x,
        world.get::<Waiter>(waiter).unwrap(),
        world.resource::<Kitchen>(),
        *world.resource::<Score>(),
        world.resource::<Tower>(),
        transients,
      ),
      (
        0.0,
        &Waiter::default(),
        &Kitchen::default(),
        Score::default(),
        &Tower::default(),
        0,
      ),
    );
  }

  #[test]
  fn scripted_opening() {
    #[track_caller]
    fn case(
      controls: Controls,
      steps: u32,
      expected: (u32, [Option<&str>; 4], &str),
    ) {
      let (world, step) = play(controls, steps);

      let status = world.resource::<Status>();

      assert_eq!(
        (
          step,
          ["lean", "score", "stack", "x"].map(|key| status.get(key)),
          world.resource::<Outcome>().0.as_str(),
        ),
        expected,
      );
    }

    case(
      Controls::default(),
      0,
      (0, [Some("3"), Some("0"), Some("3"), Some("0")], ""),
    );

    case(
      Controls::default(),
      9999,
      (
        674,
        [Some("60"), Some("4"), Some("0"), Some("0")],
        "GAME OVER",
      ),
    );

    case(
      Controls {
        axis: Vec2::new(1.0, 0.0),
        ..default()
      },
      60,
      (60, [Some("-8"), Some("0"), Some("3"), Some("23")], ""),
    );

    case(
      Controls {
        pointer: Some(Vec2::new(-120.0, 0.0)),
        held: true,
        ..default()
      },
      60,
      (60, [Some("14"), Some("0"), Some("3"), Some("-23")], ""),
    );
  }
}
