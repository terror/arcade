use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
#[require(Sprite)]
pub(crate) struct Sign(pub(crate) Direction);

impl Sign {
  pub(crate) fn point(
    belt: Res<Belt>,
    packages: Query<&Package>,
    signs: Res<Signs>,
    sprites: Query<(Entity, &Sign, Has<Spot>)>,
    mut commands: Commands,
  ) {
    let wanted = packages
      .iter()
      .find(|package| package.slot == 0)
      .map_or_else(
        || belt.scripted().and_then(|shape| signs.chute(shape)),
        |package| package.goal(*signs),
      );

    for (entity, sign, spotted) in &sprites {
      match (wanted == Some(sign.0), spotted) {
        (true, false) => {
          commands.entity(entity).insert(Spot("chute"));
        }
        (false, true) => {
          commands.entity(entity).remove::<Spot>();
        }
        _ => {}
      }
    }
  }

  pub(crate) fn show(
    memo: Res<Memo>,
    signs: Res<Signs>,
    skin: Res<Skin>,
    mut sprites: Query<(&Sign, &mut Sprite)>,
  ) {
    for (sign, mut sprite) in &mut sprites {
      let image = skin.sign(signs.shape(sign.0), memo.lit(sign.0));

      if sprite.image != image {
        sprite.image = image;
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn point() {
    #[track_caller]
    fn case(dealt: u32, front: Option<Shape>, expected: Vec<Direction>) {
      let mut world = World::new();

      world.insert_resource(Belt { dealt, ..default() });
      world.init_resource::<Signs>();

      for (slot, shape) in (1..).zip([Shape::Star]).chain((0..).zip(front)) {
        world.spawn(Package {
          kind: Kind::Plain,
          shape,
          slot,
          stamped: false,
        });
      }

      world.spawn((Sign(Direction::Down), Spot("foo")));

      for direction in [Direction::Left, Direction::Right, Direction::Up] {
        world.spawn(Sign(direction));
      }

      world.run_system_once(Sign::point).unwrap();

      assert_eq!(
        world
          .query::<(&Sign, &Spot)>()
          .iter(&world)
          .map(|(sign, _)| sign.0)
          .collect::<Vec<Direction>>(),
        expected,
      );
    }

    case(0, None, vec![Direction::Right]);
    case(6, None, vec![]);
    case(6, Some(Shape::Circle), vec![Direction::Left]);
    case(6, Some(Shape::Star), vec![Direction::Down]);
  }

  #[test]
  fn show() {
    let mut world = World::new();

    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images).unwrap();

    let expected = [
      skin.sign(Shape::Star, false),
      skin.sign(Shape::Circle, true),
      skin.sign(Shape::Square, false),
      skin.sign(Shape::Triangle, true),
    ];

    world.insert_resource(Memo {
      flash: 1.4,
      landed: Some(Order::Swap(Direction::Left, Direction::Up)),
      ..default()
    });

    world.insert_resource(skin);
    world.init_resource::<Signs>();

    let signs =
      Direction::ALL.map(|direction| world.spawn(Sign(direction)).id());

    world.run_system_once(Sign::show).unwrap();

    assert_eq!(
      signs.map(|sign| world.get::<Sprite>(sign).unwrap().image.clone()),
      expected,
    );
  }
}
