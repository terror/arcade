use super::*;

pub(crate) struct Conker;

impl Conker {
  fn reset(
    kid: Single<(&mut Kid, &mut Transform)>,
    nut: Single<&mut Nut>,
    pests: Query<Entity, With<Pest>>,
    sparks: Query<Entity, With<Lifetime>>,
    mut commands: Commands,
    mut nest: ResMut<Nest>,
    mut round: ResMut<Round>,
  ) {
    let (mut kid, mut transform) = kid.into_inner();

    *kid = Kid::default();
    transform.translation = Vec2::ZERO.extend(transform.translation.z);
    *nut.into_inner() = Nut::default();
    *nest = Nest::default();
    *round = Round::default();

    for transient in pests.iter().chain(&sparks) {
      commands.entity(transient).despawn();
    }
  }
}

impl Plugin for Conker {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Nest>()
      .init_resource::<Round>()
      .add_systems(Startup, Yard::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (
          Kid::run,
          Nut::swing,
          Nest::spawn,
          Pest::fly,
          Nut::strike,
          Pest::sting,
          Round::judge,
        )
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(Update, (Cord::draw, Hud::sync, Kid::blink));
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    bevy::{
      ecs::system::RunSystemOnce, state::app::StatesPlugin,
      time::TimeUpdateStrategy,
    },
    std::time::Duration,
  };

  fn app(controls: Controls) -> App {
    let mut app = App::new();

    app
      .add_plugins((MinimalPlugins, StatesPlugin))
      .insert_state(Phase::Playing)
      .init_resource::<Assets<Image>>()
      .init_resource::<Outcome>()
      .init_resource::<Shake>()
      .init_resource::<Status>()
      .insert_resource(controls)
      .insert_resource(Rng::new(1))
      .insert_resource(Time::<Fixed>::from_hz(120.0))
      .insert_resource(TimeUpdateStrategy::ManualDuration(
        Duration::from_millis(100),
      ))
      .add_plugins(Conker);

    app
  }

  fn status(app: &App, keys: [&str; 4]) -> [Option<String>; 4] {
    keys.map(|key| {
      app
        .world()
        .resource::<Status>()
        .get(key)
        .map(ToString::to_string)
    })
  }

  #[test]
  fn idling_loses_every_heart_then_restarts() {
    let mut app = app(Controls::default());

    let hearts = (0..200)
      .map(|_| {
        app.update();
        app.world().resource::<Round>().hearts
      })
      .collect::<Vec<u8>>();

    assert_eq!(
      (
        [2, 1, 0].map(|lost| hearts.iter().position(|left| *left == lost)),
        *app.world().resource::<State<Phase>>().get(),
        app.world().resource::<Outcome>().0.as_str(),
        status(&app, ["hearts", "score", "speed", "x"]),
      ),
      (
        [Some(75), Some(109), Some(155)],
        Phase::Over,
        "GAME OVER",
        [
          Some("0".into()),
          Some("0".into()),
          Some("0".into()),
          Some("0".into()),
        ],
      ),
    );

    app
      .world_mut()
      .resource_mut::<NextState<Phase>>()
      .set(Phase::Playing);

    app.update();

    assert_eq!(
      (
        *app.world().resource::<Round>(),
        *app.world().resource::<State<Phase>>().get(),
        status(&app, ["hearts", "husks", "score", "wasps"]),
      ),
      (
        Round::default(),
        Phase::Playing,
        [
          Some("3".into()),
          Some("0".into()),
          Some("0".into()),
          Some("0".into()),
        ],
      ),
    );
  }

  #[test]
  fn reset() {
    let mut world = World::new();

    world.insert_resource(Nest {
      spawned: 9,
      ..default()
    });

    world.insert_resource(Round {
      combo: 2,
      cracked: 1,
      guard: 1.0,
      hearts: 0,
      score: 30,
      squashed: 12,
    });

    world.spawn(Lifetime::new(9.0));
    world.spawn(Pest::new(Kind::Wasp));

    let kid = world
      .spawn((
        Kid {
          velocity: Vec2::new(9.0, 0.0),
        },
        Transform::from_xyz(50.0, 40.0, 3.0),
      ))
      .id();

    let nut = world
      .spawn(Nut {
        position: Vec2::new(70.0, 40.0),
        tail: Vec2::new(60.0, 40.0),
        velocity: Vec2::new(0.0, 200.0),
      })
      .id();

    world.run_system_once(Conker::reset).unwrap();

    let transients = world
      .query_filtered::<(), Or<(With<Pest>, With<Lifetime>)>>()
      .iter(&world)
      .count();

    assert_eq!(
      (
        world.get::<Kid>(kid),
        world.get::<Transform>(kid).unwrap().translation,
        world.get::<Nut>(nut),
        world.resource::<Nest>(),
        world.resource::<Round>(),
        transients,
      ),
      (
        Some(&Kid::default()),
        Vec3::new(0.0, 0.0, 3.0),
        Some(&Nut::default()),
        &Nest::default(),
        &Round::default(),
        0,
      ),
    );
  }

  #[test]
  fn running_right_moves_the_kid() {
    let mut app = app(Controls {
      axis: Vec2::X,
      ..default()
    });

    for _ in 0..5 {
      app.update();
    }

    assert_eq!(
      status(&app, ["hearts", "score", "speed", "x"]),
      [
        Some("3".into()),
        Some("0".into()),
        Some("89".into()),
        Some("32".into()),
      ],
    );
  }
}
