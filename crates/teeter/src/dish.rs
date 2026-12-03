use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Dish(pub(crate) Kind);

impl Dish {
  const FLICK: f32 = 0.25;

  const REACH: Vec2 = Vec2::new(12.0, 5.0);

  pub(crate) fn bundle(
    kind: Kind,
    skin: &Skin,
    position: Vec2,
    velocity: Vec2,
  ) -> impl Bundle {
    (
      Self(kind),
      Animation::new(skin.frames(kind), Self::FLICK),
      Body {
        acceleration: Vec2::new(0.0, -kind.gravity()),
        drag: 0.0,
        velocity,
      },
      Sprite::from_image(skin.dish(kind)),
      Transform::from_translation(position.extend(4.0)),
    )
  }

  pub(crate) fn fall(
    dishes: Query<(Entity, &Dish, &Body, &Transform)>,
    waiter: Single<&Transform, With<Waiter>>,
    mut commands: Commands,
    mut score: ResMut<Score>,
    mut shake: ResMut<Shake>,
    mut tower: ResMut<Tower>,
  ) {
    let pivot = Waiter::pivot(&waiter);

    for (entity, dish, body, transform) in &dishes {
      let position = transform.translation.xy();

      let gap = position - tower.top(pivot);

      if tower.spill.is_none()
        && body.velocity.y < 0.0
        && gap.abs().cmple(Self::REACH).all()
      {
        let stack = tower.dishes.len();

        score.0 += tower.catch(dish.0, gap.x / Self::REACH.x, body.velocity.x);

        if tower.dishes.len() < stack {
          Burst::spawn(&mut commands, position, Ink::Gold, 12);
          commands.spawn(Sound::Fanfare);
        } else {
          commands.spawn(Sound::Coin);
        }
      } else if position.y <= Cafe::FLOOR {
        tower.flinch(dish.0, gap.x);
        shake.jolt(dish.0.heft());
        Burst::spawn(&mut commands, position, dish.0.ink(), 6);
        commands.spawn(Sound::Pop);
      } else {
        continue;
      }

      commands.entity(entity).despawn();
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn fall() {
    #[track_caller]
    fn case(
      tower: Tower,
      position: Vec2,
      velocity: Vec2,
      expected: (usize, usize, u32, f32, usize),
      cues: &[Sound],
    ) {
      let mut world = World::new();

      world.insert_resource(tower);
      world.init_resource::<Score>();
      world.init_resource::<Shake>();

      world
        .spawn((Waiter::default(), Transform::from_xyz(0.0, Waiter::Y, 2.0)));

      world.spawn(Dish::bundle(
        Kind::Teapot,
        &Skin::default(),
        position,
        velocity,
      ));

      world.run_system_once(Dish::fall).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      let dishes = world.query::<&Dish>().iter(&world).count();

      let sparks = world.query::<&Body>().iter(&world).count() - dishes;

      let tower = world.resource::<Tower>();

      assert_eq!(
        (
          dishes,
          tower.dishes.len(),
          world.resource::<Score>().0,
          tower.spin,
          sparks,
        ),
        expected,
      );
    }

    let upright = || Tower {
      lean: 0.0,
      ..default()
    };

    let down = Vec2::new(0.0, -10.0);

    case(
      upright(),
      Vec2::new(0.0, 20.0),
      down,
      (1, 3, 0, 0.0, 0),
      &[],
    );
    case(
      upright(),
      Vec2::new(6.0, -44.0),
      down,
      (0, 4, 4, 0.05, 0),
      &[Sound::Coin],
    );
    case(
      upright(),
      Vec2::new(6.0, -44.0),
      -down,
      (1, 3, 0, 0.0, 0),
      &[],
    );
    case(
      upright(),
      Vec2::new(13.0, -44.0),
      down,
      (1, 3, 0, 0.0, 0),
      &[],
    );
    case(
      upright(),
      Vec2::new(0.0, -40.0),
      down,
      (1, 3, 0, 0.0, 0),
      &[],
    );
    case(
      upright(),
      Vec2::new(50.0, -88.0),
      down,
      (0, 3, 0, -0.06, 6),
      &[Sound::Pop],
    );

    case(
      Tower {
        dishes: vec![Kind::Plate; 15],
        lean: 0.0,
        ..default()
      },
      Vec2::new(0.0, -10.0),
      down,
      (0, 3, 116, 0.0, 12),
      &[Sound::Fanfare],
    );

    case(
      Tower {
        spill: Some(Timer::default()),
        ..upright()
      },
      Vec2::new(6.0, -44.0),
      down,
      (1, 3, 0, 0.0, 0),
      &[],
    );
  }
}
