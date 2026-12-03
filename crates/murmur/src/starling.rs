use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Starling;

impl Starling {
  const BOUNDS: Vec2 = Vec2::new(156.0, 96.0);

  const COHESION: f32 = 5.0;

  const DRAG: f32 = 5.0;

  const FOLLOW: f32 = 20.0;

  pub(crate) const HOME: [Vec2; 12] = [
    Vec2::new(7.0, 2.0),
    Vec2::new(-3.0, 7.0),
    Vec2::new(-6.0, -4.0),
    Vec2::new(4.0, -7.0),
    Vec2::new(13.0, -5.0),
    Vec2::new(10.0, 10.0),
    Vec2::new(-1.0, 15.0),
    Vec2::new(-12.0, 9.0),
    Vec2::new(-15.0, -2.0),
    Vec2::new(-9.0, -13.0),
    Vec2::new(3.0, -16.0),
    Vec2::new(15.0, 4.0),
  ];

  pub(crate) const LIMIT: usize = 40;

  const RANGE: f32 = 14.0;

  const SEPARATION: f32 = 600.0;

  const SWIRL: f32 = 2.0;

  const THRUST: f32 = 700.0;

  fn beat(position: Vec2) -> f32 {
    0.1 + (position.x + position.y).rem_euclid(5.0) * 0.01
  }

  pub(crate) fn bundle(skin: &Skin, position: Vec2) -> impl Bundle {
    let [frame, _] = &skin.starling;

    (
      Starling,
      Animation::new(skin.starling.to_vec(), Self::beat(position)),
      Body {
        drag: Self::DRAG,
        ..default()
      },
      Sprite::from_image(frame.clone()),
      Transform::from_translation(position.extend(3.0)),
    )
  }

  pub(crate) fn flock(
    leader: Single<&Transform, (With<Leader>, Without<Starling>)>,
    scatter: Res<Scatter>,
    mut flock: Query<(&mut Body, &mut Transform), With<Starling>>,
  ) {
    let lead = leader.translation.xy();

    let points = flock
      .iter()
      .map(|(_, transform)| transform.translation.xy())
      .collect::<Vec<Vec2>>();

    let Some(center) = Self::mean(points.iter().copied()) else {
      return;
    };

    let grip = if scatter.loose.is_finished() {
      1.0
    } else {
      0.0
    };

    for (mut body, mut transform) in &mut flock {
      let position = transform.translation.xy();

      let toward = lead - position;

      let pull = toward * Self::FOLLOW
        + toward.perp() * Self::SWIRL
        + (center - position) * Self::COHESION;

      let push = points
        .iter()
        .chain([&lead])
        .map(|other| position - other)
        .filter(|gap| gap.length() < Self::RANGE)
        .filter_map(|gap| {
          Some(gap.try_normalize()? * (1.0 - gap.length() / Self::RANGE))
        })
        .sum::<Vec2>();

      body.acceleration =
        (pull * grip + push * Self::SEPARATION).clamp_length_max(Self::THRUST);

      transform.translation = position
        .clamp(-Self::BOUNDS, Self::BOUNDS)
        .extend(transform.translation.z);
    }
  }

  pub(crate) fn mean(points: impl Iterator<Item = Vec2>) -> Option<Vec2> {
    let (sum, count) = points.fold((Vec2::ZERO, 0.0), |(sum, count), point| {
      (sum + point, count + 1.0)
    });

    (count > 0.0).then(|| sum / count)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn flock() {
    #[track_caller]
    fn case(loose: bool, flock: &[f32], expected: Vec<(f32, Vec2)>) {
      let mut world = World::new();

      let mut scatter = Scatter::default();

      if loose {
        scatter.loose.reset();
      }

      world.insert_resource(scatter);
      world.spawn((Leader, Transform::default()));

      for x in flock {
        world.spawn((
          Starling,
          Body::default(),
          Transform::from_xyz(*x, 0.0, 3.0),
        ));
      }

      world.run_system_once(Starling::flock).unwrap();

      assert_eq!(
        world
          .query_filtered::<(&Transform, &Body), With<Starling>>()
          .iter(&world)
          .map(|(transform, body)| (transform.translation.x, body.acceleration))
          .collect::<Vec<(f32, Vec2)>>(),
        expected,
      );
    }

    case(false, &[], vec![]);
    case(false, &[30.0], vec![(30.0, Vec2::new(-600.0, -60.0))]);
    case(true, &[30.0], vec![(30.0, Vec2::ZERO)]);
    case(
      false,
      &[200.0],
      vec![(156.0, Vec2::new(-696.52606, -69.6526))],
    );

    case(
      false,
      &[30.0, 37.0],
      vec![
        (30.0, Vec2::new(-698.38776, -47.482_452)),
        (37.0, Vec2::new(-457.5, -74.0)),
      ],
    );
  }
}
