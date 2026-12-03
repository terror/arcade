use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
#[require(Transient)]
pub(crate) struct Ball {
  pub(crate) cell: I16Vec2,
  pub(crate) ink: Ink,
}

impl Ball {
  const CRUMBS: u8 = 8;

  const JOLT: f32 = 4.0;

  const MOOD: f32 = 0.5;

  pub(crate) const SPEED: f32 = 150.0;

  fn cup(self) -> Cup {
    Cup(u8::try_from(self.cell.x / 2).unwrap_or_default())
  }

  pub(crate) fn land(
    balls: Query<(Entity, &Ball, &Glide, &Transform)>,
    lattice: Res<Lattice>,
    skin: Res<Skin>,
    mut commands: Commands,
    mut round: ResMut<Round>,
    mut shake: ResMut<Shake>,
  ) {
    for (entity, ball, glide, transform) in &balls {
      if ball.cell.y <= lattice.rows
        || transform.translation.xy() != glide.target
      {
        continue;
      }

      let cup = ball.cup();

      let fed = cup.ink() == ball.ink;

      let (face, crumbs) = if fed {
        (Face::Chomp, ball.ink)
      } else {
        (Face::Burp, Ink::Lime)
      };

      if !fed {
        shake.jolt(Self::JOLT);
      }

      let strikes = round.strikes;

      round.feed(cup.0, fed);

      commands.spawn(if fed && round.strikes < strikes {
        Sound::Chime
      } else if fed {
        Sound::Coin
      } else {
        Sound::Hurt
      });

      Burst::spawn(&mut commands, cup.mouth(), crumbs, Self::CRUMBS);

      commands.entity(entity).despawn();

      commands.spawn((
        Transient,
        Lifetime::new(Self::MOOD),
        Sprite::from_image(skin.face(face, cup.ink())),
        Transform::from_translation(cup.seat().as_vec2().extend(3.0)),
      ));
    }
  }

  pub(crate) fn roll(
    mut balls: Query<(&mut Ball, &mut Glide, &Transform)>,
    mut commands: Commands,
    mut lattice: ResMut<Lattice>,
    mut round: ResMut<Round>,
  ) {
    for (mut ball, mut glide, transform) in &mut balls {
      if ball.cell.y > lattice.rows
        || transform.translation.xy() != glide.target
      {
        continue;
      }

      if ball.cell.y == lattice.rows {
        ball.cell.y += 1;
        glide.target = ball.cup().mouth();
        continue;
      }

      let (lean, flips) = lattice.pass(ball.cell);

      round.flips += u32::from(flips);
      ball.cell += I16Vec2::new(lean.shift(), 1);
      glide.target = Board::perch(ball.cell);

      commands.spawn(Sound::Bounce);
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn world(cell: (i16, i16), ink: Ink, gap: f32) -> (World, Entity) {
    let mut world = World::new();

    world.init_resource::<Lattice>();
    world.init_resource::<Round>();
    world.init_resource::<Shake>();
    world.init_resource::<Skin>();

    let ball = world
      .spawn((
        Ball {
          cell: I16Vec2::new(cell.0, cell.1),
          ink,
        },
        Glide {
          speed: 1.0,
          target: Vec2::new(2.0, 3.0),
        },
        Transform::from_xyz(2.0, 3.0 + gap, 4.0),
      ))
      .id();

    (world, ball)
  }

  #[test]
  fn land() {
    #[track_caller]
    fn case(
      cell: (i16, i16),
      ink: Ink,
      gap: f32,
      round: Round,
      expected: (Round, usize, usize),
      cues: &[Sound],
    ) {
      let (mut world, _) = world(cell, ink, gap);

      world.insert_resource(round);

      world.run_system_once(Ball::land).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      let counts = (
        world.query::<&Ball>().iter(&world).count(),
        world.query::<&Lifetime>().iter(&world).count(),
      );

      assert_eq!((*world.resource::<Round>(), counts.0, counts.1), expected,);
    }

    case(
      (4, 3),
      Ink::Aqua,
      0.0,
      Round::default(),
      (Round::default(), 1, 0),
      &[],
    );

    case(
      (4, 4),
      Ink::Aqua,
      1.0,
      Round::default(),
      (Round::default(), 1, 0),
      &[],
    );

    case(
      (4, 4),
      Ink::Aqua,
      0.0,
      Round::default(),
      (
        Round {
          cup: Some(2),
          score: 10,
          streak: 1,
          ..default()
        },
        0,
        9,
      ),
      &[Sound::Coin],
    );

    case(
      (4, 4),
      Ink::Aqua,
      0.0,
      Round {
        streak: 2,
        strikes: 1,
        ..default()
      },
      (
        Round {
          cup: Some(2),
          score: 30,
          streak: 3,
          ..default()
        },
        0,
        9,
      ),
      &[Sound::Chime],
    );

    case(
      (6, 4),
      Ink::Aqua,
      0.0,
      Round::default(),
      (
        Round {
          cup: Some(3),
          strikes: 1,
          ..default()
        },
        0,
        9,
      ),
      &[Sound::Hurt],
    );
  }

  #[test]
  fn roll() {
    #[track_caller]
    fn case(
      cell: (i16, i16),
      gap: f32,
      expected: ((i16, i16), (f32, f32), u32),
      cues: &[Sound],
    ) {
      let (mut world, ball) = world(cell, Ink::Aqua, gap);

      world.run_system_once(Ball::roll).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      let cell = world.get::<Ball>(ball).unwrap().cell;

      let target = world.get::<Glide>(ball).unwrap().target;

      assert_eq!(
        (
          (cell.x, cell.y),
          (target.x, target.y),
          world.resource::<Round>().flips,
        ),
        expected,
      );
    }

    case((5, 0), 1.0, ((5, 0), (2.0, 3.0), 0), &[]);
    case((5, 0), 0.0, ((4, 1), (-20.0, 40.0), 1), &[Sound::Bounce]);
    case((4, 1), 0.0, ((5, 2), (0.0, 14.0), 1), &[Sound::Bounce]);
    case((0, 1), 0.0, ((1, 2), (-80.0, 14.0), 0), &[Sound::Bounce]);
    case((4, 3), 0.0, ((4, 4), (-20.0, -78.0), 0), &[]);
    case((4, 4), 0.0, ((4, 4), (2.0, 3.0), 0), &[]);
  }
}
