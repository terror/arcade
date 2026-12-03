use super::*;

#[derive(Component)]
pub(crate) struct Cord;

impl Cord {
  pub(crate) const SIZE: u16 = 112;

  pub(crate) fn draw(
    cord: Single<(&mut Canvas, &mut Transform), With<Cord>>,
    kid: Single<&Transform, (With<Kid>, Without<Cord>)>,
    nut: Single<&Nut>,
  ) {
    let (mut canvas, mut transform) = cord.into_inner();

    let origin = kid.translation.truncate().round();

    let bitmap = Self::paint(&nut, origin);

    if canvas.0 != bitmap {
      canvas.0 = bitmap;
    }

    let translation = origin.extend(transform.translation.z);

    if transform.translation != translation {
      transform.translation = translation;
    }
  }

  pub(crate) fn paint(nut: &Nut, origin: Vec2) -> Bitmap {
    let [line, rim, core] = nut.inks();

    let local = |point: Vec2| (point - origin).round().as_i16vec2();

    let end = local(nut.position);

    let mut bitmap = Bitmap::new(Self::SIZE, Self::SIZE);

    bitmap.line(I16Vec2::ZERO, end, line);
    bitmap.line(local(nut.tail), end, rim);
    bitmap.disc(end, 4, rim);
    bitmap.disc(end, 3, core);
    bitmap.plot(end + I16Vec2::new(-1, 1), Ink::Bone);

    bitmap
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn draw() {
    let mut world = World::new();

    world.spawn((Kid::default(), Transform::from_xyz(20.4, -9.6, 3.0)));

    world.spawn(Nut {
      position: Vec2::new(40.0, -10.0),
      tail: Vec2::new(40.0, 0.0),
      velocity: Vec2::new(0.0, -150.0),
    });

    let cord = world
      .spawn((
        Cord,
        Canvas(Bitmap::new(Cord::SIZE, Cord::SIZE)),
        Transform::from_xyz(0.0, 0.0, 2.0),
      ))
      .id();

    world.run_system_once(Cord::draw).unwrap();

    let canvas = &world.get::<Canvas>(cord).unwrap().0;

    let count = |ink: Ink| {
      canvas
        .pixels()
        .filter(|(_, _, pixel)| *pixel == ink)
        .count()
    };

    assert_eq!(
      (
        world.get::<Transform>(cord).unwrap().translation,
        canvas.size(),
        [Ink::Mist, Ink::Ember, Ink::Gold, Ink::Bone].map(count),
      ),
      (
        Vec3::new(20.0, -10.0, 2.0),
        Vec2::splat(112.0),
        [16, 30, 36, 1]
      ),
    );
  }
}
