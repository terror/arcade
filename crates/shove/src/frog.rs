use super::*;

#[derive(Component)]
pub(crate) struct Frog;

impl Frog {
  pub(crate) const BOB: f32 = 0.4;

  const DROPS: u8 = 16;

  pub(crate) const LAYER: f32 = 4.0;

  pub(crate) fn draw(
    frog: Single<(Entity, &mut Glide, &mut Visibility), With<Frog>>,
    raft: Res<Raft>,
    mut commands: Commands,
  ) {
    let (entity, mut glide, mut visibility) = frog.into_inner();

    glide.target = Board::spot(raft.frog);

    if raft.afloat() {
      visibility.set_if_neq(Visibility::Inherited);
    } else {
      visibility.set_if_neq(Visibility::Hidden);
      Burst::spawn(&mut commands, glide.target, Ink::Bone, Self::DROPS);
    }

    if raft.afloat() && raft.brink() {
      commands.entity(entity).insert(Spot("brink"));
    } else {
      commands.entity(entity).remove::<Spot>();
    }
  }

  pub(crate) fn frames() -> Result<[Bitmap; 2]> {
    Ok([
      Bitmap::parse(
        "
        ..999......999..
        .95559999995559.
        .95059999995059.
        9999999999999999
        999a99999999a999
        9999aaaaaaaa9999
        9999999999999999
        .99999999999999.
        .ffffffffffffff.
        .ffffff55ffffff.
        ..9999ffff9999..
        .999..ffff..999.
        9999........9999
        a9a9........9a9a
        ",
      )?,
      Bitmap::parse(
        "
        ................
        ..999......999..
        .95559999995559.
        .95059999995059.
        9999999999999999
        999a99999999a999
        9999aaaaaaaa9999
        9999999999999999
        .ffffffffffffff.
        .ffffff55ffffff.
        ..9999ffff9999..
        .999..ffff..999.
        9999........9999
        a9a9........9a9a
        ",
      )?,
    ])
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn draw() {
    #[track_caller]
    fn case(column: i16, expected: (Vec2, Visibility, usize, Option<&str>)) {
      let mut world = World::new();

      world.insert_resource(Raft {
        frog: I16Vec2::new(column, 4),
        ..default()
      });

      let frog = world
        .spawn((
          Frog,
          Glide {
            speed: 0.0,
            target: Vec2::ZERO,
          },
          Spot("foo"),
          Visibility::Hidden,
        ))
        .id();

      world.run_system_once(Frog::draw).unwrap();

      assert_eq!(
        (
          world.get::<Glide>(frog).unwrap().target,
          *world.get::<Visibility>(frog).unwrap(),
          world.query::<&Lifetime>().iter(&world).count(),
          world.get::<Spot>(frog).map(|spot| spot.0),
        ),
        expected,
      );
    }

    case(3, (Vec2::new(-20.0, 0.0), Visibility::Inherited, 0, None));
    case(
      8,
      (
        Vec2::new(80.0, 0.0),
        Visibility::Inherited,
        0,
        Some("brink"),
      ),
    );
    case(-1, (Vec2::new(-94.0, 0.0), Visibility::Hidden, 16, None));
  }

  #[test]
  fn frames() {
    assert_eq!(
      Frog::frames()
        .unwrap()
        .map(|frame| (frame.width(), frame.height())),
      [(16, 14), (16, 14)],
    );
  }
}
