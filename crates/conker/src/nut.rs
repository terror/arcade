use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
pub(crate) struct Nut {
  pub(crate) position: Vec2,
  pub(crate) tail: Vec2,
  pub(crate) velocity: Vec2,
}

impl Nut {
  const BOUNCE: f32 = 0.5;

  const DRAG: f32 = 1.0;

  const GROWTH: &str = "LONGER STRING!";

  const HOME: Vec2 = Vec2::new(-12.0, 0.0);

  const LIMIT: f32 = 600.0;

  const NUDGE: f32 = 120.0;

  const RADIUS: f32 = 7.0;

  const TRAIL: f32 = 0.2;

  pub(crate) fn inks(&self) -> [Ink; 3] {
    let speed = self.velocity.length();

    if speed >= Kind::Husk.threshold() {
      [Ink::Bone, Ink::Gold, Ink::Bone]
    } else if speed >= Kind::Wasp.threshold() {
      [Ink::Mist, Ink::Ember, Ink::Gold]
    } else {
      [Ink::Slate, Ink::Wine, Ink::Ember]
    }
  }

  pub(crate) fn strike(
    nut: Single<&mut Nut>,
    mut commands: Commands,
    mut pests: Query<(Entity, &mut Pest, &Transform)>,
    mut round: ResMut<Round>,
  ) {
    let mut nut = nut.into_inner();

    for (entity, mut pest, transform) in &mut pests {
      let position = transform.translation.truncate();

      let offset = position - nut.position;

      if offset.length() > Self::RADIUS + pest.kind.radius() {
        continue;
      }

      if nut.velocity.length() >= pest.kind.threshold() {
        commands.entity(entity).despawn();
        commands.spawn(Sound::Pop);

        Burst::spawn(&mut commands, position, pest.kind.ink(), 8);

        if round.squash(pest.kind) {
          commands.spawn(Sound::Chime);

          commands.spawn((
            Label::new(Self::GROWTH, Ink::Gold, 1),
            Lifetime::new(1.5),
            Transform::from_xyz(0.0, 84.0, 6.0),
          ));
        }

        continue;
      }

      let away = offset.normalize_or(Vec2::X);

      let closing = nut.velocity.dot(away);

      pest.velocity = away * Self::NUDGE;

      if closing > 0.0 {
        nut.velocity -= away * closing * (1.0 + Self::BOUNCE);
      }
    }
  }

  pub(crate) fn swing(
    kid: Single<&Transform, With<Kid>>,
    nut: Single<&mut Nut>,
    time: Res<Time>,
    mut round: ResMut<Round>,
  ) {
    let mut nut = nut.into_inner();

    let delta = time.delta_secs();

    if delta <= 0.0 {
      return;
    }

    let anchor = kid.translation.truncate();

    let offset = nut.position + nut.velocity * delta - anchor;

    let position = (anchor + offset.clamp_length_max(round.length()))
      .clamp(-Yard::EDGE, Yard::EDGE);

    nut.velocity = ((position - nut.position) / delta
      * (1.0 - Self::DRAG * delta))
      .clamp_length_max(Self::LIMIT);

    nut.tail = nut.tail.lerp(position, Self::TRAIL);
    nut.position = position;

    if round.combo > 0 && nut.velocity.length() < Kind::Wasp.threshold() {
      round.combo = 0;
    }
  }
}

impl Default for Nut {
  fn default() -> Self {
    Self {
      position: Self::HOME,
      tail: Self::HOME,
      velocity: Vec2::ZERO,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn inks() {
    #[track_caller]
    fn case(speed: f32, expected: [Ink; 3]) {
      assert_eq!(
        Nut {
          velocity: Vec2::new(0.0, speed),
          ..default()
        }
        .inks(),
        expected,
      );
    }

    case(119.0, [Ink::Slate, Ink::Wine, Ink::Ember]);
    case(120.0, [Ink::Mist, Ink::Ember, Ink::Gold]);
    case(200.0, [Ink::Bone, Ink::Gold, Ink::Bone]);
  }

  #[test]
  fn strike() {
    #[track_caller]
    fn case(
      speed: f32,
      squashed: u32,
      expected: (Vec2, Option<Vec2>, Round, usize, &[Sound]),
    ) {
      let mut world = World::new();

      world.insert_resource(Round {
        squashed,
        ..default()
      });

      let nut = world
        .spawn(Nut {
          position: Vec2::new(10.0, 0.0),
          tail: Vec2::ZERO,
          velocity: Vec2::new(speed, 0.0),
        })
        .id();

      let pest = world
        .spawn((Pest::new(Kind::Wasp), Transform::from_xyz(18.0, 0.0, 4.0)))
        .id();

      world.spawn((Pest::new(Kind::Wasp), Transform::from_xyz(23.0, 0.0, 4.0)));

      world.run_system_once(Nut::strike).unwrap();

      let extras = world
        .query_filtered::<(), Or<(With<Lifetime>, With<Label>)>>()
        .iter(&world)
        .count();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          world.get::<Nut>(nut).unwrap().velocity,
          world.get::<Pest>(pest).map(|pest| pest.velocity),
          *world.resource::<Round>(),
          extras,
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case(
      100.0,
      0,
      (
        Vec2::new(-50.0, 0.0),
        Some(Vec2::new(120.0, 0.0)),
        Round::default(),
        0,
        &[],
      ),
    );

    case(
      -100.0,
      0,
      (
        Vec2::new(-100.0, 0.0),
        Some(Vec2::new(120.0, 0.0)),
        Round::default(),
        0,
        &[],
      ),
    );

    case(
      120.0,
      0,
      (
        Vec2::new(120.0, 0.0),
        None,
        Round {
          combo: 1,
          score: 10,
          squashed: 1,
          ..default()
        },
        8,
        &[Sound::Pop],
      ),
    );

    case(
      120.0,
      9,
      (
        Vec2::new(120.0, 0.0),
        None,
        Round {
          combo: 1,
          score: 10,
          squashed: 10,
          ..default()
        },
        9,
        &[Sound::Pop, Sound::Chime],
      ),
    );
  }

  #[test]
  fn swing() {
    #[track_caller]
    fn case(start: Nut, expected: (Nut, u32)) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(100));

      world.insert_resource(Round {
        combo: 3,
        ..default()
      });

      world.insert_resource(time);

      world.spawn((Kid::default(), Transform::from_xyz(100.0, 0.0, 3.0)));

      let nut = world.spawn(start).id();

      world.run_system_once(Nut::swing).unwrap();

      assert_eq!(
        (
          *world.get::<Nut>(nut).unwrap(),
          world.resource::<Round>().combo
        ),
        expected,
      );
    }

    case(
      Nut {
        position: Vec2::new(90.0, 0.0),
        tail: Vec2::new(90.0, 0.0),
        velocity: Vec2::new(0.0, 50.0),
      },
      (
        Nut {
          position: Vec2::new(90.0, 5.0),
          tail: Vec2::new(90.0, 1.0),
          velocity: Vec2::new(0.0, 45.0),
        },
        0,
      ),
    );

    case(
      Nut {
        position: Vec2::new(60.0, 0.0),
        tail: Vec2::new(60.0, 0.0),
        velocity: Vec2::ZERO,
      },
      (
        Nut {
          position: Vec2::new(76.0, 0.0),
          tail: Vec2::new(63.2, 0.0),
          velocity: Vec2::new(144.0, 0.0),
        },
        3,
      ),
    );

    case(
      Nut {
        position: Vec2::new(120.0, 0.0),
        tail: Vec2::new(120.0, 0.0),
        velocity: Vec2::new(500.0, 0.0),
      },
      (
        Nut {
          position: Vec2::new(124.0, 0.0),
          tail: Vec2::new(120.8, 0.0),
          velocity: Vec2::new(36.0, 0.0),
        },
        0,
      ),
    );
  }
}
