use super::*;

pub(crate) struct Rubble;

impl Rubble {
  fn reset(
    ball: Single<&mut Ball>,
    bricks: Query<Entity, With<Brick>>,
    paddle: Single<&mut Transform, With<Paddle>>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut progress: ResMut<Progress>,
    mut serve: ResMut<Serve>,
  ) -> Result<(), BevyError> {
    let mut ball = ball.into_inner();
    let mut paddle = paddle.into_inner();

    ball.velocity = Vec2::ZERO;
    paddle.translation.x = 0.0;
    *progress = Progress::default();
    *serve = Serve::default();

    for brick in &bricks {
      commands.entity(brick).despawn();
    }

    Level::spawn(&mut commands, &mut images, progress.level)?;

    Ok(())
  }
}

impl Plugin for Rubble {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Progress>()
      .init_resource::<Serve>()
      .add_systems(Startup, Field::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (Paddle::player, Ball::travel, Brick::shatter, Level::advance)
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (Hud::sync, Progress::judge).run_if(resource_changed::<Progress>),
      );
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn reset() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();
    world.init_resource::<Serve>();

    world.insert_resource(Progress {
      level: 2,
      lives: 0,
      returns: 4,
      score: 30,
    });

    world.spawn(Brick);

    let ball = world
      .spawn(Ball {
        velocity: Vec2::ONE,
      })
      .id();

    let paddle = world
      .spawn((Paddle, Transform::from_xyz(50.0, 0.0, 0.0)))
      .id();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Rubble::reset)
      .unwrap()
      .unwrap();

    assert_eq!(
      (
        world.get::<Ball>(ball).unwrap().velocity,
        world.get::<Transform>(paddle).unwrap().translation.x,
        *world.resource::<Progress>(),
        world.query::<&Brick>().iter(&world).count(),
      ),
      (Vec2::ZERO, 0.0, Progress::default(), 78),
    );
  }
}
