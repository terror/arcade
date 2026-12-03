use super::*;

pub(crate) struct Bench;

impl Bench {
  pub(crate) const CENTER: Vec2 = Vec2::new(0.0, 10.0);

  const HUD: i16 = 112;

  pub(crate) const PACE: f32 = 24.0;

  const PULSE: f32 = 0.2;

  const SCARF: I16Vec2 = I16Vec2::new(0, -89);

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

    bitmap.fill(8, 199, 304, 20, Ink::Slate);
    bitmap.fill(9, 200, 302, 18, Ink::Void);

    let center = Self::CENTER.as_i16vec2();

    for lane in Lane::ALL {
      let end = lane.point(lane.lead).as_i16vec2();

      let side = lane.side.vector();

      let rail = I16Vec2::new(side.y, side.x) * 7;

      for rail in [rail, -rail] {
        bitmap.line(center + rail, end + rail, Ink::Dusk);
      }

      for beats in (1..6_u8).map(f32::from).filter(|beats| *beats < lane.lead) {
        bitmap.disc(lane.point(beats).as_i16vec2(), 1, Ink::Slate);
      }
    }

    bitmap.disc(center, 19, Ink::Void);

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    let center = Self::CENTER.as_i16vec2();

    let mut scarf = Scarf::default();

    for lane in Lane::ALL.into_iter().cycle().take(34) {
      scarf.weave(lane.ink);
    }

    cover.stamp(&scarf.bitmap(), Self::SCARF.x, Self::SCARF.y);
    cover.stamp(&Skin::hoop(Some(Ink::Cherry)), center.x, center.y);

    for (lane, beats, reverse) in [
      (Lane::ALL[0], 0.25, false),
      (Lane::ALL[0], 3.25, false),
      (Lane::ALL[1], 2.5, true),
      (Lane::ALL[2], 1.5, false),
    ] {
      let point = lane.point(beats).as_i16vec2();
      cover.stamp(&Skin::shuttle(lane, reverse, false), point.x, point.y);
    }

    for lane in Lane::ALL {
      let point = lane.point(lane.lead).as_i16vec2();
      cover.stamp(&Skin::spool(lane), point.x, point.y);
    }

    cover.fill(88, 139, 147, 50, Ink::Night);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, -45);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, -42);

    Ok(cover)
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images);

    commands.spawn(Self::bitmap().sprite(&mut images));

    commands.spawn((
      Canvas(Scarf::default().bitmap()),
      Transform::from_translation(Self::SCARF.as_vec2().extend(1.0)),
    ));

    commands.spawn((
      Ring,
      Sprite::from_image(skin.ring(None)),
      Transform::from_translation(Self::CENTER.extend(1.0)),
    ));

    let frames = Skin::knot()?
      .map(|frame| images.add(frame.image()))
      .to_vec();

    commands.spawn((
      Knot::default(),
      Sprite::from_image(frames.first().cloned().unwrap_or_default()),
      Animation::new(frames, Self::PULSE),
      Transform::from_translation(Self::CENTER.extend(2.0)),
      Visibility::Hidden,
    ));

    for lane in Lane::ALL {
      commands.spawn((
        Spool(lane),
        Skin::spool(lane).sprite(&mut images),
        Transform::from_translation(lane.point(lane.lead).extend(4.0)),
        Visibility::Hidden,
      ));
    }

    for (title, key, width, ink, x, y) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD, Screen::BAND),
      ("STREAK", "streak", 2, Ink::Slate, 0, Screen::BAND),
      ("ROWS", "rows", 3, Ink::Mist, Self::HUD, Screen::BAND),
      ("TANGLES", "tangles", 1, Ink::Mist, -6, -Screen::BAND),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), y.into(), 1.0),
      ));
    }

    commands.spawn((
      Label::new("/3", Ink::Mist, 1),
      Transform::from_xyz(27.0, (-Screen::BAND).into(), 1.0),
    ));

    commands.insert_resource(skin);

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn cover() {
    let cover = Bench::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Bench::setup)
      .unwrap()
      .unwrap();

    assert_eq!(
      (
        world.query::<&Canvas>().iter(&world).count(),
        world.query::<&Knot>().iter(&world).count(),
        world.query::<&Readout>().iter(&world).count(),
        world.query::<&Ring>().iter(&world).count(),
        world.query::<&Spool>().iter(&world).count(),
        world.contains_resource::<Skin>(),
      ),
      (1, 1, 4, 1, 4, true),
    );
  }
}
