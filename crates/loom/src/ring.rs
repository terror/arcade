use super::*;

#[derive(Component)]
pub(crate) struct Ring;

impl Ring {
  pub(crate) fn flash(
    shuttles: Query<&Shuttle>,
    skin: Res<Skin>,
    warp: Res<Warp>,
    mut ring: Single<&mut Sprite, With<Ring>>,
  ) {
    let image = skin
      .ring(Shuttle::due(shuttles, warp.beat).map(|shuttle| shuttle.lane.ink));

    if ring.image != image {
      ring.image = image;
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn flash() {
    #[track_caller]
    fn case(beat: f32, expected: Option<Ink>) {
      let mut world = World::new();

      let skin = Skin::new(&mut Assets::<Image>::default());

      let expected = skin.ring(expected);

      world.insert_resource(skin);
      world.insert_resource(Warp { beat, ..default() });

      world.spawn(Shuttle {
        arrival: 3.0,
        lane: Lane::ALL[0],
        reverse: false,
      });

      let ring = world.spawn((Ring, Sprite::default())).id();

      world.run_system_once(Ring::flash).unwrap();

      assert_eq!(world.get::<Sprite>(ring).unwrap().image, expected);
    }

    case(1.0, None);
    case(3.0, Some(Ink::Cherry));
  }
}
