use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Wick(pub(crate) Timer);

impl Wick {
  pub(crate) const REACH: f32 = 96.0;

  const URGENT: f32 = 0.25;

  pub(crate) fn burn(
    rack: Res<Rack>,
    time: Res<Time>,
    mut chain: ResMut<Chain>,
    mut wick: ResMut<Wick>,
  ) {
    if chain.launches.is_empty() && wick.0.tick(time.delta()).just_finished() {
      *chain = Chain::ignite(rack.reaction());
    }
  }

  pub(crate) fn draw(
    cord: Single<(&mut Sprite, &mut Transform), With<Cord>>,
    spark: Single<&mut Transform, (With<Spark>, Without<Cord>)>,
    wick: Res<Wick>,
  ) {
    let left = wick.0.fraction_remaining();

    let reach = (Self::REACH * left).round();

    let ink = if left < Self::URGENT {
      Ink::Cherry
    } else {
      Ink::Bone
    };

    let (mut sprite, mut transform) = cord.into_inner();

    sprite.color = ink.into();
    sprite.custom_size = Some(Vec2::new(reach * 2.0, 2.0));
    transform.translation.x = reach - Self::REACH;

    spark.into_inner().translation.x = reach * 2.0 - Self::REACH;
  }

  pub(crate) fn new(seconds: f32) -> Self {
    Self(Timer::from_seconds(seconds, TimerMode::Once))
  }
}

impl Default for Wick {
  fn default() -> Self {
    Self::new(Round::default().fuse())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn burn() {
    #[track_caller]
    fn case(elapsed: u64, running: usize, expected: usize) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(Chain::ignite(vec![
        Launch {
          cell: I16Vec2::ZERO,
          flights: Vec::new(),
        };
        running
      ]));

      world.insert_resource(time);
      world.init_resource::<Rack>();
      world.init_resource::<Wick>();

      world.run_system_once(Wick::burn).unwrap();

      assert_eq!(world.resource::<Chain>().launches.len(), expected);
    }

    case(5900, 0, 0);
    case(6000, 0, 3);
    case(6000, 1, 1);
  }

  #[test]
  fn draw() {
    #[track_caller]
    fn case(elapsed: u64, expected: (Option<Vec2>, Ink, f32, f32)) {
      let mut world = World::new();

      let mut wick = Wick::new(4.0);
      wick.0.tick(Duration::from_millis(elapsed));

      world.insert_resource(wick);

      let cord = world
        .spawn((Cord, Sprite::default(), Transform::default()))
        .id();

      let spark = world.spawn((Spark, Transform::default())).id();

      world.run_system_once(Wick::draw).unwrap();

      let sprite = world.get::<Sprite>(cord).unwrap();

      assert_eq!(
        (
          sprite.custom_size,
          sprite.color,
          world.get::<Transform>(cord).unwrap().translation.x,
          world.get::<Transform>(spark).unwrap().translation.x,
        ),
        (expected.0, expected.1.into(), expected.2, expected.3),
      );
    }

    case(0, (Some(Vec2::new(192.0, 2.0)), Ink::Bone, 0.0, 96.0));
    case(2000, (Some(Vec2::new(96.0, 2.0)), Ink::Bone, -48.0, 0.0));
    case(
      3500,
      (Some(Vec2::new(24.0, 2.0)), Ink::Cherry, -84.0, -72.0),
    );
  }
}
