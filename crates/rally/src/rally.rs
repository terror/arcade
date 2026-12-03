use super::*;

pub(crate) struct Rally;

impl Rally {
  fn reset(
    ball: Single<(&mut Ball, &mut Transform), Without<Paddle>>,
    mut paddles: Query<&mut Transform, With<Paddle>>,
    mut rng: ResMut<Rng>,
    mut score: ResMut<Score>,
    mut serve: ResMut<Serve>,
  ) {
    let (mut ball, mut transform) = ball.into_inner();

    ball.velocity = Vec2::ZERO;
    transform.translation = Vec3::new(0.0, 0.0, transform.translation.z);

    for mut paddle in &mut paddles {
      paddle.translation.y = 0.0;
    }

    *score = Score::default();

    *serve = Serve::new(if rng.roll() < 0.5 {
      Side::Left
    } else {
      Side::Right
    });
  }
}

impl Plugin for Rally {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Score>()
      .insert_resource(Serve::new(Side::Left))
      .add_systems(Startup, Court::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (Paddle::player, Paddle::cpu, Ball::travel)
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (Score::judge, Tally::sync).run_if(resource_changed::<Score>),
      );
  }
}
