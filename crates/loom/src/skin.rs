use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  rings: HashMap<Option<Ink>, Handle<Image>>,
  shuttles: HashMap<(Ink, bool), Vec<Handle<Image>>>,
}

impl Skin {
  const OPEN: usize = 4;

  pub(crate) fn frames(&self, lane: Lane, reverse: bool) -> Vec<Handle<Image>> {
    self
      .shuttles
      .get(&(lane.ink, reverse))
      .cloned()
      .unwrap_or_default()
  }

  pub(crate) fn hoop(ink: Option<Ink>) -> Bitmap {
    let mut bitmap = Bitmap::new(37, 37);

    if let Some(ink) = ink {
      let (light, _) = ink.shades();

      bitmap.ring(I16Vec2::ZERO, 17, ink);
      bitmap.ring(I16Vec2::ZERO, 16, ink);
      bitmap.ring(I16Vec2::ZERO, 15, light);
    } else {
      bitmap.ring(I16Vec2::ZERO, 16, Ink::Slate);
    }

    bitmap
  }

  pub(crate) fn knot() -> Result<[Bitmap; 2]> {
    Ok([
      Bitmap::parse(
        "
        .88...88.
        8558.8558
        85.888.58
        .8885888.
        85.888.58
        8558.8558
        .88...88.
        ",
      )?
      .scale(2),
      Bitmap::parse(
        "
        .55...55.
        5885.5885
        58.555.85
        .5558555.
        58.555.85
        5885.5885
        .55...55.
        ",
      )?
      .scale(2),
    ])
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Self {
    let rings = Lane::ALL
      .into_iter()
      .map(|lane| Some(lane.ink))
      .chain([None])
      .map(|ink| (ink, images.add(Self::hoop(ink).image())))
      .collect();

    let shuttles = Lane::ALL
      .into_iter()
      .flat_map(|lane| [(lane, false), (lane, true)])
      .map(|(lane, reverse)| {
        let [open, shut] = [false, true]
          .map(|blink| images.add(Self::shuttle(lane, reverse, blink).image()));

        let mut frames = vec![open; Self::OPEN];
        frames.push(shut);

        ((lane.ink, reverse), frames)
      })
      .collect();

    Self { rings, shuttles }
  }

  pub(crate) fn ring(&self, ink: Option<Ink>) -> Handle<Image> {
    self.rings.get(&ink).cloned().unwrap_or_default()
  }

  pub(crate) fn shuttle(lane: Lane, reverse: bool, blink: bool) -> Bitmap {
    let (light, dark) = lane.ink.shades();

    let (body, lid) = if reverse {
      (Ink::Night, lane.ink)
    } else {
      (lane.ink, dark)
    };

    let gaze = if reverse {
      lane.side.vector()
    } else {
      lane.side.opposite().vector()
    };

    let eye = if blink {
      [(1, body), (0, lid)]
    } else {
      [(1, Ink::Bone), (0, Ink::Bone)]
    };

    let mut bitmap = Bitmap::new(11, 11);

    bitmap.disc(I16Vec2::ZERO, 5, lane.ink);
    bitmap.disc(I16Vec2::ZERO, 3, body);
    bitmap.line(I16Vec2::new(-3, 2), I16Vec2::new(-2, 3), light);
    bitmap.line(I16Vec2::new(2, -4), I16Vec2::new(4, -2), dark);

    for (left, inner) in [(-3, 1), (2, 0)] {
      for (row, ink) in eye {
        for column in 0..2 {
          bitmap.plot(I16Vec2::new(left + column, row), ink);
        }
      }

      if !blink {
        let column = if gaze.x == 0 { inner } else { gaze.x.max(0) };

        bitmap.plot(I16Vec2::new(left + column, gaze.y.max(0)), Ink::Void);
      }
    }

    bitmap
  }

  pub(crate) fn spool(lane: Lane) -> Bitmap {
    let (_, dark) = lane.ink.shades();

    let mut bitmap = Art::brick(13, 13, lane.ink);
    bitmap.fill(4, 4, 5, 5, dark);
    bitmap.fill(5, 5, 3, 3, Ink::Void);
    bitmap
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images);

    let [left, right, ..] = Lane::ALL;

    let frames = skin.frames(left, true);

    assert_eq!(
      (
        images.len(),
        frames.len(),
        frames.first() == frames.get(3),
        frames.first() == frames.last(),
        frames == skin.frames(right, true),
        skin.ring(None) == skin.ring(Some(Ink::Cherry)),
        skin.ring(Some(Ink::Bone)) == Handle::default(),
      ),
      (21, 5, true, false, false, false, true),
    );
  }

  #[test]
  fn shuttle() {
    #[track_caller]
    fn case(lane: usize, reverse: bool, blink: bool, expected: &str) {
      assert_eq!(
        Skin::shuttle(Lane::ALL[lane], reverse, blink),
        Bitmap::parse(expected).unwrap(),
      );
    }

    case(
      0,
      false,
      false,
      "
      ....666....
      ..6666666..
      .66e666666.
      .6e6666666.
      66556665566
      66506665066
      66666666666
      .66666666f.
      .6666666f6.
      ..66666f6..
      ....666....
      ",
    );

    case(
      0,
      false,
      true,
      "
      ....666....
      ..6666666..
      .66e666666.
      .6e6666666.
      66666666666
      66ff666ff66
      66666666666
      .66666666f.
      .6666666f6.
      ..66666f6..
      ....666....
      ",
    );

    case(
      3,
      true,
      false,
      "
      ....ddd....
      ..ddddddd..
      .dde111ddd.
      .de11111dd.
      dd5511155dd
      dd5011105dd
      dd1111111dd
      .dd11111d2.
      .ddd111d2d.
      ..ddddd2d..
      ....ddd....
      ",
    );
  }

  #[test]
  fn sizes() {
    assert_eq!(
      (
        Skin::hoop(None).size(),
        Skin::hoop(Some(Ink::Cherry)).pixels().count()
          > Skin::hoop(None).pixels().count(),
        Skin::knot().unwrap().map(|frame| frame.size()),
        Skin::spool(Lane::ALL[0]).size(),
      ),
      (
        Vec2::splat(37.0),
        true,
        [Vec2::new(18.0, 14.0); 2],
        Vec2::splat(13.0),
      ),
    );
  }
}
