use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
#[require(Transient)]
pub(crate) struct Fish(pub(crate) I16Vec2);

impl Fish {
  const FLOP: f32 = 0.35;

  pub(crate) const LAYER: f32 = 3.0;

  pub(crate) fn dress(
    fish: Query<Entity, Added<Fish>>,
    skin: Res<Skin>,
    mut commands: Commands,
  ) {
    for entity in &fish {
      commands.entity(entity).insert((
        Animation::new(skin.fish.to_vec(), Self::FLOP),
        Sprite::from_image(skin.fish[0].clone()),
      ));
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn dress() {
    let mut world = World::new();

    let skin = Skin::new(&mut Assets::<Image>::default()).unwrap();

    let frame = skin.fish[0].clone();

    world.insert_resource(skin);

    let fish = world.spawn(Fish(I16Vec2::ZERO)).id();

    world.run_system_once(Fish::dress).unwrap();

    assert_eq!(
      (
        world.get::<Sprite>(fish).unwrap().image == frame,
        world.get::<Animation>(fish).is_some(),
        world.get::<Transient>(fish).is_some(),
      ),
      (true, true, true),
    );
  }
}
