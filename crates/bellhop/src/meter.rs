use super::*;

#[derive(Component)]
pub(crate) struct Meter;

impl Meter {
  pub(crate) const SIZE: Vec2 = Vec2::new(10.0, 2.0);

  pub(crate) fn sync(
    guests: Query<&Guest>,
    mut meters: Query<(&ChildOf, &mut Sprite), With<Meter>>,
  ) {
    for (child, mut sprite) in &mut meters {
      let Ok(guest) = guests.get(child.parent()) else {
        continue;
      };

      let left = (guest.mood / guest.kind.patience()).min(1.0);

      let ink = if left > 0.5 {
        Ink::Lime
      } else if left > 0.25 {
        Ink::Gold
      } else {
        Ink::Cherry
      };

      sprite.color = ink.into();
      sprite.custom_size =
        Some(Vec2::new((Self::SIZE.x * left).ceil(), Self::SIZE.y));
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    #[track_caller]
    fn case(mood: f32, expected: (Ink, f32)) {
      let mut world = World::new();

      let meter = world
        .spawn((
          Guest {
            goal: 1,
            kind: Kind::Imp,
            mood,
            place: Place::Landing(2),
            ticket: 0,
          },
          children![(Meter, Sprite::default())],
        ))
        .get::<Children>()
        .and_then(|children| children.first().copied())
        .unwrap();

      world.run_system_once(Meter::sync).unwrap();

      let sprite = world.get::<Sprite>(meter).unwrap();

      assert_eq!(
        (sprite.color, sprite.custom_size),
        (expected.0.into(), Some(Vec2::new(expected.1, 2.0))),
      );
    }

    case(30.0, (Ink::Lime, 10.0));
    case(9.0, (Ink::Gold, 4.0));
    case(3.0, (Ink::Cherry, 2.0));
  }
}
