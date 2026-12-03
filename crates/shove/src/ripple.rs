use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Ripple;

impl Ripple {
  const LAYER: f32 = 2.0;

  const PULSE: f32 = 0.25;

  pub(crate) fn draw(
    raft: Res<Raft>,
    ripples: Query<Entity, With<Ripple>>,
    skin: Res<Skin>,
    mut commands: Commands,
  ) {
    for ripple in &ripples {
      commands.entity(ripple).despawn();
    }

    for arrival in &raft.arrivals {
      commands.spawn((
        Ripple,
        Sprite::from_image(skin.ripple[0].clone()),
        Animation::new(skin.ripple.to_vec(), Self::PULSE),
        Transform::from_translation(
          Board::spot(arrival.cell).extend(Self::LAYER),
        ),
      ));
    }
  }

  pub(crate) fn frames() -> [Bitmap; 2] {
    [(2, 4), (5, 7)].map(|(inner, outer)| {
      let mut bitmap = Bitmap::new(17, 17);
      bitmap.ring(I16Vec2::ZERO, inner, Ink::Aqua);
      bitmap.ring(I16Vec2::ZERO, outer, Ink::Bone);
      bitmap
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn draw() {
    let mut world = World::new();

    world.init_resource::<Skin>();

    world.insert_resource(Raft {
      arrivals: vec![Arrival {
        cell: I16Vec2::new(8, 4),
        kind: Kind::Crab,
      }],
      ..default()
    });

    world.spawn((Ripple, Transform::default()));
    world.spawn((Ripple, Transform::default()));

    world.run_system_once(Ripple::draw).unwrap();

    assert_eq!(
      world
        .query_filtered::<&Transform, With<Ripple>>()
        .iter(&world)
        .map(|transform| transform.translation)
        .collect::<Vec<Vec3>>(),
      [Vec3::new(80.0, 0.0, 2.0)],
    );
  }

  #[test]
  fn frames() {
    assert_eq!(
      Ripple::frames().map(|frame| frame.pixels().count()),
      [40, 76]
    );
  }
}
