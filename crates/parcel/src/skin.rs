use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  pub(crate) belt: Vec<Handle<Image>>,
  pub(crate) paper: Handle<Image>,
  parcels: HashMap<(Kind, Shape, bool), Vec<Handle<Image>>>,
  pub(crate) pelican: Vec<Handle<Image>>,
  signs: HashMap<(Shape, bool), Handle<Image>>,
}

impl Skin {
  pub(crate) fn belt(shift: u16) -> Bitmap {
    let mut bitmap = Bitmap::new(138, 26);

    bitmap.fill(0, 0, 138, 26, Ink::Slate);
    bitmap.fill(0, 1, 138, 1, Ink::Mist);
    bitmap.fill(0, 2, 138, 22, Ink::Dusk);

    for left in (shift..138).step_by(8) {
      bitmap.fill(left, 2, 1, 22, Ink::Night);
    }

    bitmap
  }

  fn clock(tick: bool) -> Result<Bitmap> {
    Bitmap::parse(if tick {
      "
      ..5555..
      .555555.
      55555555
      55500055
      55555555
      55555555
      .555555.
      ..5555..
      "
    } else {
      "
      ..5555..
      .550555.
      55505555
      55505555
      55555555
      55555555
      .555555.
      ..5555..
      "
    })
  }

  fn crack() -> Result<Bitmap> {
    Bitmap::parse(
      "
      .6......
      ..6.....
      .66.....
      ..6.....
      ...66...
      .....6..
      ....6...
      .....66.
      .......6
      .......6
      ",
    )
  }

  pub(crate) fn frames(&self, package: Package) -> Vec<Handle<Image>> {
    self
      .parcels
      .get(&(package.kind, package.shape, package.stamped))
      .cloned()
      .unwrap_or_default()
  }

  pub(crate) fn hatch() -> Bitmap {
    let mut bitmap = Art::brick(34, 34, Ink::Slate);
    bitmap.fill(3, 3, 28, 28, Ink::Void);
    bitmap
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    let mut parcels = HashMap::new();

    let mut signs = HashMap::new();

    for shape in Shape::ALL {
      for lit in [false, true] {
        signs
          .insert((shape, lit), images.add(Self::plaque(shape, lit)?.image()));
      }

      for (kind, stamped, ticks) in [
        (Kind::Fragile, false, 1),
        (Kind::Fragile, true, 1),
        (Kind::Plain, false, 1),
        (Kind::Ticking, false, 2),
      ] {
        let package = Package {
          kind,
          shape,
          slot: 0,
          stamped,
        };

        let frames = [false, true]
          .into_iter()
          .take(ticks)
          .map(|tick| Ok(images.add(Self::parcel(package, tick)?.image())))
          .collect::<Result<Vec<Handle<Image>>>>()?;

        parcels.insert((kind, shape, stamped), frames);
      }
    }

    let stare = images.add(Self::pelican(false)?.image());

    let blink = images.add(Self::pelican(true)?.image());

    Ok(Self {
      belt: [0, 2, 4, 6]
        .map(|shift| images.add(Self::belt(shift).image()))
        .to_vec(),
      paper: images.add(Self::paper()?.image()),
      parcels,
      pelican: [vec![stare; 5], vec![blink]].concat(),
      signs,
    })
  }

  pub(crate) fn paper() -> Result<Bitmap> {
    Bitmap::parse(
      "
      .5555555555.
      555555555555
      554444444455
      555555555555
      554444445555
      555555555555
      554444444455
      555555555555
      554444455555
      555555555555
      555555556655
      555555556655
      555555555555
      .5555555555.
      ",
    )
  }

  pub(crate) fn parcel(package: Package, tick: bool) -> Result<Bitmap> {
    let mut bitmap = Art::brick(20, 20, package.kind.ink());

    bitmap.fill(4, 4, 12, 12, Ink::Void);
    bitmap.stamp(&package.shape.icon(package.shape.ink())?, 0, 0);

    match package.kind {
      Kind::Fragile => {
        let crack = Self::crack()?;

        bitmap.stamp(&crack, 6, 5);
        bitmap.stamp(&crack, -6, -5);

        if package.stamped {
          for (left, top, width, height) in
            [(0, 0, 20, 2), (0, 18, 20, 2), (0, 0, 2, 20), (18, 0, 2, 20)]
          {
            bitmap.fill(left, top, width, height, Ink::Cherry);
          }
        }
      }
      Kind::Plain => {}
      Kind::Ticking => bitmap.stamp(&Self::clock(tick)?, 6, 6),
    }

    Ok(bitmap)
  }

  pub(crate) fn pelican(blink: bool) -> Result<Bitmap> {
    Bitmap::parse(if blink {
      "
      ............cccccccc............
      ..........cccccccccccc..........
      ..........ccccc88ccccc..........
      ..........cccccccccccc..........
      ........dddddddddddddddd........
      ..........555555555555..........
      .........55555555555555.........
      .........55555555555555.........
      .........55505555550555.........
      .........55555777755555.........
      .........55557777775555.........
      ..........557777777755..........
      ..........577777777775..........
      ........5557888888887555........
      ......55555788888888755555......
      ....455555578888888875555554....
      ...44555555788888888755555544...
      ..4445555557888888887555555444..
      ..4445555557888888887555555444..
      ..4445555557888888887555555444..
      ..4445555555788888875555555444..
      ..4445555555788888875555555444..
      ..4445555555788888875555555444..
      ..4445555555578888755555555444..
      ...44455555557888875555555444...
      ...44455555555788755555555444...
      ....444555555578875555555444....
      ....444555555557755555555444....
      .....4455555555555555555544.....
      .....4455555555555555555544.....
      ......45555555555555555554......
      ......45555555555555555554......
      .......555555555555555555.......
      .......555555555555555555.......
      .......555555555555555555.......
      .......555555555555555555.......
      "
    } else {
      "
      ............cccccccc............
      ..........cccccccccccc..........
      ..........ccccc88ccccc..........
      ..........cccccccccccc..........
      ........dddddddddddddddd........
      ..........555555555555..........
      .........55555555555555.........
      .........55505555550555.........
      .........55505555550555.........
      .........55555777755555.........
      .........55557777775555.........
      ..........557777777755..........
      ..........577777777775..........
      ........5557888888887555........
      ......55555788888888755555......
      ....455555578888888875555554....
      ...44555555788888888755555544...
      ..4445555557888888887555555444..
      ..4445555557888888887555555444..
      ..4445555557888888887555555444..
      ..4445555555788888875555555444..
      ..4445555555788888875555555444..
      ..4445555555788888875555555444..
      ..4445555555578888755555555444..
      ...44455555557888875555555444...
      ...44455555555788755555555444...
      ....444555555578875555555444....
      ....444555555557755555555444....
      .....4455555555555555555544.....
      .....4455555555555555555544.....
      ......45555555555555555554......
      ......45555555555555555554......
      .......555555555555555555.......
      .......555555555555555555.......
      .......555555555555555555.......
      .......555555555555555555.......
      "
    })
  }

  pub(crate) fn plaque(shape: Shape, lit: bool) -> Result<Bitmap> {
    let (ground, ink) = if lit {
      (Ink::Bone, Ink::Void)
    } else {
      (Ink::Void, shape.ink())
    };

    let mut bitmap = Bitmap::new(26, 26);

    bitmap.fill(0, 0, 26, 26, ground);
    bitmap.stamp(&shape.icon(ink)?.scale(2), 0, 0);

    Ok(bitmap)
  }

  pub(crate) fn sign(&self, shape: Shape, lit: bool) -> Handle<Image> {
    self.signs.get(&(shape, lit)).cloned().unwrap_or_default()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn package(kind: Kind, stamped: bool) -> Package {
    Package {
      kind,
      shape: Shape::Star,
      slot: 0,
      stamped,
    }
  }

  #[test]
  fn new() {
    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images).unwrap();

    assert_eq!(
      (
        images.len(),
        skin.belt.len(),
        skin.pelican.len(),
        skin.frames(package(Kind::Plain, false)).len(),
        skin.frames(package(Kind::Ticking, false)).len(),
        skin.frames(package(Kind::Plain, true)).len(),
        skin.sign(Shape::Star, false) == skin.sign(Shape::Star, true),
      ),
      (35, 4, 6, 1, 2, 0, false),
    );
  }

  #[test]
  fn parcel() {
    #[track_caller]
    fn case(kind: Kind, stamped: bool, tick: bool, expected: [usize; 3]) {
      let bitmap = Skin::parcel(package(kind, stamped), tick).unwrap();

      assert_eq!(
        (
          bitmap.size(),
          [Ink::Bone, Ink::Cherry, Ink::Orchid].map(|ink| {
            bitmap.pixels().filter(|pixel| pixel.2 == ink).count()
          }),
        ),
        (Vec2::splat(20.0), expected),
      );
    }

    case(Kind::Plain, false, false, [0, 39, 56]);
    case(Kind::Fragile, false, false, [197, 26, 56]);
    case(Kind::Fragile, true, false, [98, 161, 56]);
    case(Kind::Ticking, false, false, [49, 33, 56]);
    case(Kind::Ticking, false, true, [49, 33, 56]);
  }

  #[test]
  fn sizes() {
    assert_eq!(
      (
        Skin::belt(0).size(),
        Skin::hatch().size(),
        Skin::paper().unwrap().size(),
        Skin::pelican(false).unwrap().size(),
        Skin::pelican(true).unwrap().size(),
        Skin::plaque(Shape::Circle, true).unwrap().size(),
      ),
      (
        Vec2::new(138.0, 26.0),
        Vec2::splat(34.0),
        Vec2::new(12.0, 14.0),
        Vec2::new(32.0, 36.0),
        Vec2::new(32.0, 36.0),
        Vec2::splat(26.0),
      ),
    );
  }
}
