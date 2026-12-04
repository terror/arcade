use super::*;

pub(crate) struct Muster;

impl Muster {
  fn reset(mut dog: Single<&mut Dog>, mut round: ResMut<Round>) {
    **dog = Dog::default();
    *round = Round::default();
  }
}

impl Plugin for Muster {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Round>()
      .add_systems(Startup, Meadow::setup)
      .add_systems(OnEnter(Phase::Playing), (Self::reset, Round::deal).chain())
      .add_systems(
        FixedUpdate,
        (
          Round::deal,
          Dog::run,
          Wolf::arrive,
          Sheep::steer,
          Wolf::prowl,
          Sheep::pen,
          Round::judge,
        )
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          Dog::bark.run_if(in_state(Phase::Playing)),
          Sheep::dress,
          Gait::pose,
          Depth::sort,
          Daylight::drain,
          Hud::sync,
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
  };

  const KEYS: [&str; 6] = ["fails", "penned", "round", "score", "sheep", "x"];

  fn app(controls: Controls) -> App {
    let mut app = App::new();

    app
      .add_plugins((MinimalPlugins, StatesPlugin))
      .insert_resource(controls)
      .insert_resource(Rng::new(1))
      .insert_resource(Time::<Fixed>::from_hz(120.0))
      .insert_resource(TimeUpdateStrategy::ManualDuration(
        Duration::from_millis(50),
      ))
      .init_resource::<Assets<Image>>()
      .init_resource::<Outcome>()
      .init_resource::<Shake>()
      .init_resource::<Status>()
      .init_state::<Phase>()
      .add_plugins(Muster);

    app.update();

    start(&mut app);

    app
  }

  fn start(app: &mut App) {
    app
      .world_mut()
      .resource_mut::<NextState<Phase>>()
      .set(Phase::Playing);

    app.update();
  }

  fn status(app: &App) -> [String; 6] {
    KEYS.map(|key| {
      app
        .world()
        .resource::<Status>()
        .get(key)
        .unwrap_or_default()
        .into()
    })
  }

  #[test]
  fn herding_the_opening_sheep() {
    let mut app = app(Controls {
      axis: Vec2::X,
      ..default()
    });

    let opening = status(&app);

    let mut updates = 0;

    while app.world().resource::<Round>().number == 1 && updates < 400 {
      app.update();
      updates += 1;
    }

    assert_eq!(
      (opening, updates, status(&app)),
      (
        ["0", "0", "1", "0", "1", "-116"].map(String::from),
        62,
        ["0", "0", "2", "55", "0", "145"].map(String::from),
      ),
    );
  }

  #[test]
  fn idling_until_nightfall() {
    let mut app = app(Controls::default());

    let mut updates = 0;

    while *app.world().resource::<State<Phase>>().get() != Phase::Over
      && updates < 2000
    {
      app.update();
      updates += 1;
    }

    let over = (
      updates,
      app.world().resource::<Outcome>().0.clone(),
      status(&app),
    );

    start(&mut app);

    assert_eq!(
      (over, status(&app)),
      (
        (
          721,
          "NIGHTFALL".into(),
          ["3", "0", "1", "0", "1", "-120"].map(String::from),
        ),
        ["0", "0", "1", "0", "1", "-120"].map(String::from),
      ),
    );
  }

  #[test]
  fn reset() {
    let mut world = World::new();

    world.insert_resource(Round {
      dealt: true,
      fails: 3,
      score: 90,
      ..Round::new(4)
    });

    let dog = world
      .spawn(Dog {
        barks: 2,
        breath: Timer::from_seconds(9.0, TimerMode::Once),
        press: 1.0,
        roused: 1,
      })
      .id();

    world.run_system_once(Muster::reset).unwrap();

    assert_eq!(
      (world.get::<Dog>(dog).unwrap(), world.resource::<Round>()),
      (&Dog::default(), &Round::default()),
    );
  }
}
