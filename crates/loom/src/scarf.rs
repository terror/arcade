use super::*;

#[derive(Debug, Default, PartialEq, Resource)]
pub(crate) struct Scarf(pub(crate) Vec<Ink>);

impl Scarf {
  const CAPACITY: usize = 50;

  const HEIGHT: u16 = 16;

  const STITCH: u16 = 6;

  const WIDTH: u16 = 300;

  pub(crate) fn bitmap(&self) -> Bitmap {
    let mut bitmap = Bitmap::new(Self::WIDTH, Self::HEIGHT);

    for (left, ink) in (0..).step_by(Self::STITCH.into()).zip(&self.0) {
      let (light, dark) = ink.shades();

      bitmap.fill(left, 0, Self::STITCH, Self::HEIGHT, *ink);
      bitmap.fill(left, 0, Self::STITCH, 1, light);

      for top in 1..Self::HEIGHT {
        for column in (top % 3..Self::STITCH).step_by(3) {
          bitmap.fill(left + column, top, 1, 1, dark);
        }
      }
    }

    bitmap
  }

  pub(crate) fn draw(scarf: Res<Scarf>, mut canvas: Single<&mut Canvas>) {
    canvas.0 = scarf.bitmap();
  }

  pub(crate) fn weave(&mut self, ink: Ink) {
    if self.0.len() == Self::CAPACITY {
      self.0.remove(0);
    }

    self.0.push(ink);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn bitmap() {
    let stitch = Bitmap::parse(
      "
      eeeeee
      6f66f6
      66f66f
      f66f66
      6f66f6
      66f66f
      f66f66
      6f66f6
      66f66f
      f66f66
      6f66f6
      66f66f
      f66f66
      6f66f6
      66f66f
      f66f66
      ",
    )
    .unwrap();

    let mut expected = Bitmap::new(300, 16);
    expected.stamp(&stitch, -147, 0);

    assert_eq!(Scarf(vec![Ink::Cherry]).bitmap(), expected);
  }

  #[test]
  fn draw() {
    let mut world = World::new();

    world.insert_resource(Scarf(vec![Ink::Cherry]));

    let canvas = world.spawn(Canvas(Bitmap::new(1, 1))).id();

    world.run_system_once(Scarf::draw).unwrap();

    assert_eq!(
      world.get::<Canvas>(canvas).unwrap().0,
      Scarf(vec![Ink::Cherry]).bitmap(),
    );
  }

  #[test]
  fn weave() {
    let mut scarf = Scarf::default();

    for ink in [Ink::Cherry, Ink::Aqua].into_iter().cycle().take(51) {
      scarf.weave(ink);
    }

    assert_eq!(
      (scarf.0.len(), scarf.0.first(), scarf.0.last()),
      (50, Some(&Ink::Aqua), Some(&Ink::Cherry)),
    );
  }
}
