use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  cars: [Handle<Image>; 4],
  guests: HashMap<Kind, [Handle<Image>; 2]>,
}

impl Skin {
  const DRIPS: [(u16, u16); 4] = [(6, 4), (14, 6), (23, 3), (31, 5)];

  pub(crate) fn cabin(open: bool, gummed: bool) -> Bitmap {
    let mut bitmap = Bitmap::new(40, 28);

    bitmap.fill(0, 0, 40, 28, Ink::Slate);
    bitmap.fill(0, 0, 40, 1, Ink::Mist);
    bitmap.fill(2, 2, 36, 24, Ink::Dusk);
    bitmap.fill(0, 2, 2, 24, Ink::Gold);

    if open {
      bitmap.fill(0, 5, 2, 21, Ink::Dusk);
    }

    if gummed {
      for (left, height) in Self::DRIPS {
        bitmap.fill(left, 0, 3, height, Ink::Lime);
      }
    }

    bitmap
  }

  pub(crate) fn car(&self, open: bool, gummed: bool) -> Handle<Image> {
    self.cars[Self::index(open, gummed)].clone()
  }

  pub(crate) fn frames(&self, kind: Kind) -> Vec<Handle<Image>> {
    self
      .guests
      .get(&kind)
      .map_or_default(|frames| frames.to_vec())
  }

  fn index(open: bool, gummed: bool) -> usize {
    usize::from(open) + 2 * usize::from(gummed)
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    let guests = Kind::ALL
      .into_iter()
      .map(|kind| {
        Ok((kind, kind.frames()?.map(|frame| images.add(frame.image()))))
      })
      .collect::<Result<HashMap<Kind, [Handle<Image>; 2]>>>()?;

    Ok(Self {
      cars: [(false, false), (true, false), (false, true), (true, true)]
        .map(|(open, gummed)| images.add(Self::cabin(open, gummed).image())),
      guests,
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn cabin() {
    #[track_caller]
    fn case(open: bool, gummed: bool, expected: (usize, usize)) {
      let cabin = Skin::cabin(open, gummed);

      let count =
        |ink| cabin.pixels().filter(|(_, _, pixel)| *pixel == ink).count();

      assert_eq!((count(Ink::Gold), count(Ink::Lime)), expected);
    }

    case(false, false, (48, 0));
    case(true, false, (6, 0));
    case(false, true, (48, 54));
  }

  #[test]
  fn new() {
    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images).unwrap();

    assert_eq!(
      (
        images.len(),
        Skin::cabin(true, true).size(),
        skin.car(true, false) == skin.cars[1],
        skin.car(true, true) == skin.cars[3],
        skin.frames(Kind::Ghost).len(),
        Skin::default().frames(Kind::Ghost).len(),
      ),
      (16, Car::SIZE, true, true, 2, 0),
    );
  }
}
