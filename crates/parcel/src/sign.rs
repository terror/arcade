use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
#[require(Sprite)]
pub(crate) struct Sign(pub(crate) Direction);

impl Sign {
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
