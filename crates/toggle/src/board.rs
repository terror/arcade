use super::*;

pub(crate) struct Board;

impl Board {
  pub(crate) const HOPPER: i16 = 86;

  const HUD: i16 = 112;

  const PANEL: i16 = 138;

  const PITCH: I16Vec2 = I16Vec2::new(20, 26);

  const QUEUE: [i16; 3] = [68, 52, 36];

  const REST: i16 = 6;

  const TITLE: i16 = 92;

  const TOP: i16 = 60;

  fn bitmap() -> Bitmap {
    let mut bitmap = Art::frame();

    for left in [10, 286] {
      bitmap.fill(left, 36, 24, 64, Ink::Slate);
      bitmap.fill(left + 1, 37, 22, 62, Ink::Mist);
      bitmap.fill(left + 2, 38, 20, 60, Ink::Void);
    }

    for (left, top, width, height) in [
      (38, 22, 2, 190),
      (280, 22, 2, 190),
      (40, 23, 240, 2),
      (40, 210, 240, 2),
    ] {
      bitmap.fill(left, top, width, height, Ink::Slate);
    }

    for left in (79..240).step_by(40) {
      bitmap.fill(left, 192, 2, 18, Ink::Slate);
    }

    let mut peg = Bitmap::new(2, 2);
    peg.fill(0, 0, 2, 2, Ink::Dusk);

    for cell in Lattice::slots() {
      let slot = Self::slot(cell);
      bitmap.stamp(&peg, slot.x, slot.y);
    }

    bitmap
  }

  pub(crate) fn cover() -> Result<Bitmap> {
    let mut cover = Self::bitmap();

    for cell in Lattice::slots().filter(|cell| !(1..=2).contains(&cell.y)) {
      let slot = Self::slot(cell);

      let bitmap = if Lattice::edge(cell) {
        Paddle::beam(Lattice::guard(cell.x), Ink::Slate)
      } else {
        Paddle {
          lean: if (cell.x / 2 + cell.y) % 2 == 0 {
            Lean::Left
          } else {
            Lean::Right
          },
          temper: if cell.x == 5 {
            Temper::Stirring
          } else {
            Temper::Alert
          },
        }
        .bitmap()
      };

      cover.stamp(&bitmap, slot.x, slot.y);
    }

    for cup in (0..Cup::COUNT).map(Cup) {
      let seat = cup.seat();
      cover.stamp(&Face::Gaze.bitmap(cup.ink())?, seat.x, seat.y);
    }

    cover.stamp(&Skin::funnel()?, -40, Self::HOPPER);

    for (ink, x, y) in [
      (Ink::Aqua, -40, Self::HOPPER),
      (Ink::Gold, 28, -32),
      (Ink::Gold, Self::PANEL, Self::QUEUE[0]),
      (Ink::Cherry, Self::PANEL, Self::QUEUE[1]),
      (Ink::Aqua, Self::PANEL, Self::QUEUE[2]),
    ] {
      cover.stamp(&Skin::gumball(ink)?, x, y);
    }

    cover.stamp(&Art::bar(8, 40, Ink::Lime), -Self::PANEL, 44);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Dusk)?.scale(6), 3, 18);
    cover.stamp(&Bitmap::text(GAME.name, Ink::Bone)?.scale(6), 0, 21);

    Ok(cover)
  }

  pub(crate) fn perch(cell: I16Vec2) -> Vec2 {
    (Self::slot(cell) + I16Vec2::new(0, Self::REST)).as_vec2()
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) -> Result<(), BevyError> {
    let skin = Skin::new(&mut images)?;

    let spout = Hopper::spout(Hopper::default().chute);

    commands.spawn(Self::bitmap().sprite(&mut images));

    commands.spawn((
      Funnel,
      Glide {
        speed: Funnel::SPEED,
        target: spout,
      },
      Sprite::from_image(skin.funnel.clone()),
      Transform::from_translation(spout.extend(3.0)),
      children![(
        Preview(0),
        Sprite::default(),
        Transform::from_xyz(0.0, 0.0, 1.0),
      )],
    ));

    for (index, y) in (1..).zip(Self::QUEUE) {
      commands.spawn((
        Preview(index),
        Sprite::default(),
        Transform::from_xyz(Self::PANEL.into(), y.into(), 2.0),
      ));
    }

    commands.spawn((Aim, Spot("aim")));

    commands.spawn((
      Gauge,
      Sprite::from_color(Ink::Lime, Gauge::SIZE),
      Transform::from_translation(
        (Gauge::BASE + Vec2::Y * Gauge::SIZE.y / 2.0).extend(2.0),
      ),
    ));

    for cell in Lattice::slots() {
      commands.spawn((
        Slot(cell),
        Sprite::default(),
        Transform::from_translation(Self::slot(cell).as_vec2().extend(2.0)),
      ));
    }

    for cup in (0..Cup::COUNT).map(Cup) {
      let frames =
        [Face::Gaze, Face::Glance].map(|face| skin.face(face, cup.ink()));

      commands.spawn((
        Animation::new(frames.to_vec(), Cup::BLINK + 0.07 * f32::from(cup.0)),
        Sprite::from_image(skin.face(Face::Gaze, cup.ink())),
        Transform::from_translation(cup.seat().as_vec2().extend(2.0)),
      ));
    }

    for (title, key, width, ink, x, y) in [
      ("SCORE", "score", 5, Ink::Bone, -Self::HUD, Screen::BAND),
      ("LEVEL", "level", 2, Ink::Mist, Self::HUD, Screen::BAND),
      (
        "STRIKES",
        "strikes",
        1,
        Ink::Slate,
        -Self::HUD,
        -Screen::BAND,
      ),
      ("STREAK", "streak", 2, Ink::Slate, Self::HUD, -Screen::BAND),
    ] {
      commands.spawn((
        Readout::bundle(title, key, width, ink),
        Transform::from_xyz(x.into(), y.into(), 1.0),
      ));
    }

    for (text, x) in [("DROP", -Self::PANEL), ("NEXT", Self::PANEL)] {
      commands.spawn((
        Label::new(text, Ink::Mist, 1),
        Transform::from_xyz(x.into(), Self::TITLE.into(), 1.0),
      ));
    }

    commands.insert_resource(skin);

    Ok(())
  }

  pub(crate) fn slot(cell: I16Vec2) -> I16Vec2 {
    I16Vec2::new(
      (cell.x - 5) * Self::PITCH.x,
      Self::TOP - cell.y * Self::PITCH.y,
    )
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn cover() {
    let cover = Board::cover().unwrap();
    assert_eq!((cover.width(), cover.height()), (320, 240));
  }

  #[test]
  fn setup() {
    let mut world = World::new();

    world.init_resource::<Assets<Image>>();

    world
      .run_system_once::<_, Result<(), BevyError>, _>(Board::setup)
      .unwrap()
      .unwrap();

    assert_eq!(
      (
        world.query::<&Animation>().iter(&world).count(),
        world.query::<&Funnel>().iter(&world).count(),
        world.query::<&Gauge>().iter(&world).count(),
        world.query::<&Label>().iter(&world).count(),
        world.query::<&Preview>().iter(&world).count(),
        world.query::<&Readout>().iter(&world).count(),
        world.query::<&Slot>().iter(&world).count(),
        world
          .query_filtered::<&Spot, With<Aim>>()
          .single(&world)
          .unwrap()
          .0,
        world.contains_resource::<Skin>(),
      ),
      (6, 1, 1, 6, 4, 4, 27, "aim", true),
    );
  }

  #[test]
  fn places() {
    #[track_caller]
    fn case(cell: (i16, i16), expected: ((i16, i16), (f32, f32))) {
      let cell = I16Vec2::new(cell.0, cell.1);

      let (slot, perch) = (Board::slot(cell), Board::perch(cell));

      assert_eq!(((slot.x, slot.y), (perch.x, perch.y)), expected);
    }

    case((5, 0), ((0, 60), (0.0, 66.0)));
    case((0, 1), ((-100, 34), (-100.0, 40.0)));
    case((10, 5), ((100, -70), (100.0, -64.0)));
  }
}
