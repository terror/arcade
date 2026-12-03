use super::*;

pub(crate) struct Coil;

impl Coil {
  fn reset(
    mut berry: ResMut<Berry>,
    mut pulse: ResMut<Pulse>,
    mut snake: ResMut<Snake>,
  ) {
    *berry = Berry::default();
    *pulse = Pulse::default();
    *snake = Snake::default();
  }
}

impl Plugin for Coil {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Berry>()
      .init_resource::<Pulse>()
      .init_resource::<Snake>()
      .add_systems(Startup, Pit::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(FixedUpdate, Snake::crawl.run_if(in_state(Phase::Playing)))
      .add_systems(
        Update,
        (
          Snake::steer.run_if(in_state(Phase::Playing)),
          (Snake::draw, Hud::sync).run_if(resource_changed::<Snake>),
        ),
      );
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn reset() {
    let mut world = World::new();

    world.insert_resource(Berry(I16Vec2::ZERO));
    world.insert_resource(Pulse(Timer::from_seconds(9.0, TimerMode::Once)));

    world.insert_resource(Snake {
      heading: Direction::Up,
      ..default()
    });

    world.run_system_once(Coil::reset).unwrap();

    assert_eq!(
      (
        world.resource::<Berry>(),
        world.resource::<Pulse>().0.duration(),
        world.resource::<Snake>(),
      ),
      (
        &Berry(I16Vec2::new(25, 12)),
        Duration::from_millis(125),
        &Snake::default(),
      ),
    );
  }
}
