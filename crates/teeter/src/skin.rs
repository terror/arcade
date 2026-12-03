use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  cake: Vec<Handle<Image>>,
  cat: Vec<Handle<Image>>,
  plate: Vec<Handle<Image>>,
  teapot: Vec<Handle<Image>>,
  pub(crate) waiter: [Handle<Image>; 2],
}

impl Skin {
  pub(crate) fn chef() -> Result<Bitmap> {
    Bitmap::parse(
      "
      ..555555..
      .55555555.
      5555555555
      5555555555
      .55555555.
      ..555555..
      ..888888..
      ..808808..
      ..888888..
      ..886688..
      ",
    )
  }

  pub(crate) fn dish(&self, kind: Kind) -> Handle<Image> {
    self.frames(kind).first().cloned().unwrap_or_default()
  }

  fn dishes(
    images: &mut Assets<Image>,
    kind: Kind,
  ) -> Result<Vec<Handle<Image>>> {
    Ok(
      kind
        .frames()?
        .iter()
        .map(|frame| images.add(frame.image()))
        .collect(),
    )
  }

  pub(crate) fn frames(&self, kind: Kind) -> Vec<Handle<Image>> {
    match kind {
      Kind::Cake => self.cake.clone(),
      Kind::Cat => self.cat.clone(),
      Kind::Plate => self.plate.clone(),
      Kind::Teapot => self.teapot.clone(),
    }
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    Ok(Self {
      cake: Self::dishes(images, Kind::Cake)?,
      cat: Self::dishes(images, Kind::Cat)?,
      plate: Self::dishes(images, Kind::Plate)?,
      teapot: Self::dishes(images, Kind::Teapot)?,
      waiter: [
        images.add(Self::waiter(false)?.image()),
        images.add(Self::waiter(true)?.image()),
      ],
    })
  }

  pub(crate) fn waiter(stride: bool) -> Result<Bitmap> {
    let torso = Bitmap::parse(
      "
      44444444444444444
      .333333333333333.
      .88...fffff...88.
      .55..fffffff..55.
      .55..f88888f..55.
      .55..8808088..55.
      .55..8888888..55.
      .555..88688..555.
      ..555..666..555..
      ...5555c6c5555...
      ....55ccccc55....
      .....5ccccc5.....
      .....ccccccc.....
      .....ccccccc.....
      .....ddddddd.....
      ......ddddd......
      ",
    )?;

    let hub = I16Vec2::new(0, -10);

    let (spokes, pedals) = if stride {
      ([I16Vec2::new(3, 3), I16Vec2::new(3, -3)], [-12, -8])
    } else {
      ([I16Vec2::new(5, 0), I16Vec2::new(0, 5)], [-8, -12])
    };

    let mut bitmap = Bitmap::new(17, 33);

    bitmap.ring(hub, 6, Ink::Mist);

    for spoke in spokes {
      bitmap.line(hub - spoke, hub + spoke, Ink::Slate);
    }

    bitmap.line(I16Vec2::ZERO, hub, Ink::Slate);
    bitmap.plot(hub, Ink::Bone);

    for (side, pedal) in [-1, 1].into_iter().zip(pedals) {
      for shift in [0, -side] {
        let shift = I16Vec2::new(shift, 0);
        let knee = I16Vec2::new(side * 4, pedal / 2) + shift;
        let foot = I16Vec2::new(side * 3, pedal) + shift;
        bitmap.line(I16Vec2::new(side * 2, 0) + shift, knee, Ink::Violet);
        bitmap.line(knee, foot, Ink::Violet);
        bitmap.plot(foot, Ink::Bone);
      }
    }

    bitmap.stamp(&torso, 0, 8);

    Ok(bitmap)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images).unwrap();

    assert_eq!(
      (
        images.len(),
        Skin::waiter(false).unwrap().size(),
        Skin::waiter(false).unwrap() == Skin::waiter(true).unwrap(),
        [Kind::Cake, Kind::Cat, Kind::Plate, Kind::Teapot]
          .map(|kind| skin.frames(kind).len()),
        skin.dish(Kind::Cat) == skin.cat[0],
        Skin::default().dish(Kind::Cat) == Handle::default(),
      ),
      (8, Waiter::SIZE, false, [2, 2, 1, 1], true, true),
    );
  }
}
