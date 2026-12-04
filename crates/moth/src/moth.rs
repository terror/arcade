use super::*;

pub(crate) struct Moth;

impl Moth {
  fn reset(
    flier: Single<(&mut Flier, &mut Transform)>,
    props: Query<Entity, With<Prop>>,
    skin: Res<Skin>,
    mut climb: ResMut<Climb>,
    mut commands: Commands,
    mut course: ResMut<Course>,
    mut rng: ResMut<Rng>,
  ) {
    for prop in &props {
      commands.entity(prop).despawn();
    }

    *climb = Climb::default();
    *course = Course::default();

    let home = course.spawn(&mut commands, &mut rng, &skin);

    course.fill(&mut commands, &mut rng, &skin);

    let (mut flier, mut transform) = flier.into_inner();

    *flier = Flier::perch(home);

    transform.translation = (Course::OPENING[0].as_vec2()
      + Vec2::X * Flier::ORBIT)
      .extend(transform.translation.z);
  }
}

impl Plugin for Moth {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Climb>()
      .init_resource::<Course>()
      .add_systems(Startup, (Sky::setup, Self::reset).chain())
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (
          Lantern::drift,
          Flier::fly,
          Firefly::catch,
          Sky::scroll.pipe(Prop::sink),
          Course::extend,
          Flier::judge,
        )
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          (Flier::grip, Lantern::beckon)
            .chain()
            .run_if(in_state(Phase::Playing)),
          Hud::sync,
          Lantern::glow,
        )
          .chain(),
      );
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

  #[test]
  fn reset() {
    let mut world = World::new();

    world.insert_resource(Rng::new(1));
    world.init_resource::<Skin>();

    world.insert_resource(Climb {
      bonus: 25,
      carry: 0.5,
      flights: 3,
      height: 90,
      hops: 2,
    });

    world.insert_resource(Course {
      count: 9,
      top: Vec2::new(5.0, 120.0),
    });

    let stale = world.spawn(Prop).id();

    let flier = world
      .spawn((
        Flier {
          grip: Grip::Held,
          ..default()
        },
        Transform::from_xyz(50.0, -120.0, 3.0),
      ))
      .id();

    world.run_system_once(Moth::reset).unwrap();

    let home = world
      .query::<(Entity, &Lantern)>()
      .iter(&world)
      .find(|(_, lantern)| lantern.fuel == Lantern::PATIENCE)
      .map(|(entity, _)| entity);

    assert_eq!(
      (
        *world.resource::<Climb>(),
        world.resource::<Course>().count,
        world.get::<Flier>(flier).copied(),
        world.get::<Transform>(flier).unwrap().translation,
        world.get_entity(stale).is_ok(),
      ),
      (
        Climb::default(),
        5,
        home.map(Flier::perch),
        Vec3::new(28.0, -30.0, 3.0),
        false,
      ),
    );
  }

  #[test]
  fn session() {
    fn hold(app: &mut App, held: bool, frames: usize) {
      app.insert_resource(Controls { held, ..default() });

      for _ in 0..frames {
        app.update();
      }
    }

    fn start(app: &mut App) {
      app
        .world_mut()
        .resource_mut::<NextState<Phase>>()
        .set(Phase::Playing);

      app.update();
    }

    #[track_caller]
    fn status(app: &App, expected: [&str; 4]) {
      let status = app.world().resource::<Status>();

      assert_eq!(
        ["flights", "height", "latched", "score"].map(|key| status.get(key)),
        expected.map(Some),
      );
    }

    let mut app = App::new();

    app
      .add_plugins((MinimalPlugins, StatesPlugin))
      .init_state::<Phase>()
      .insert_resource(Rng::new(1))
      .insert_resource(Time::<Fixed>::from_hz(120.0))
      .insert_resource(TimeUpdateStrategy::ManualDuration(
        Duration::from_millis(25),
      ))
      .init_resource::<Assets<Image>>()
      .init_resource::<Controls>()
      .init_resource::<Outcome>()
      .init_resource::<Shake>()
      .init_resource::<Status>()
      .add_plugins(Moth);

    start(&mut app);
    status(&app, ["0", "0", "true", "0"]);

    let world = app.world_mut();

    assert_eq!(
      world
        .query_filtered::<&Spot, With<Flier>>()
        .single(world)
        .unwrap()
        .0,
      "moth",
    );

    hold(&mut app, true, 24);
    status(&app, ["0", "0", "true", "0"]);

    hold(&mut app, false, 1);
    status(&app, ["1", "0", "false", "0"]);

    hold(&mut app, false, 400);

    assert_eq!(
      (
        *app.world().resource::<State<Phase>>().get(),
        app.world().resource::<Outcome>().0.as_str(),
      ),
      (Phase::Over, "GAME OVER"),
    );

    start(&mut app);
    status(&app, ["0", "0", "true", "0"]);
  }
}
