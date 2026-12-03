use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Hopper {
  pub(crate) armed: bool,
  pub(crate) chute: i16,
  pub(crate) dealt: usize,
  pub(crate) queue: VecDeque<Ink>,
}

impl Hopper {
  const GRID: Grid = Grid {
    columns: 5,
    rows: 1,
    size: 40,
  };

  const QUEUE: usize = 4;

  const REACH: f32 = 99.0;

  const SCRIPT: [Ink; 8] = [
    Ink::Aqua,
    Ink::Gold,
    Ink::Cherry,
    Ink::Aqua,
    Ink::Cherry,
    Ink::Cherry,
    Ink::Gold,
    Ink::Gold,
  ];

  pub(crate) fn draw(
    funnel: Single<&mut Glide, With<Funnel>>,
    hopper: Res<Hopper>,
    skin: Res<Skin>,
    mut previews: Query<(&Preview, &mut Sprite)>,
  ) {
    let mut funnel = funnel.into_inner();

    funnel.target = Self::spout(hopper.chute);

    for (preview, mut sprite) in &mut previews {
      if let Some(ink) = hopper.queue.get(preview.0) {
        sprite.image = skin.ball(*ink);
      }
    }
  }

  pub(crate) fn refill(mut hopper: ResMut<Hopper>, mut rng: ResMut<Rng>) {
    if hopper.queue.len() >= Self::QUEUE {
      return;
    }

    let ink = Self::SCRIPT
      .get(hopper.dealt)
      .copied()
      .or_else(|| rng.pick(&Cup::INKS))
      .unwrap_or(Ink::Cherry);

    hopper.dealt += 1;
    hopper.queue.push_back(ink);
  }

  pub(crate) fn spout(chute: i16) -> Vec2 {
    Vec2::new(
      Self::GRID.center(I16Vec2::new(chute, 0)).x.into(),
      Board::HOPPER.into(),
    )
  }

  pub(crate) fn steer(
    balls: Query<(), With<Ball>>,
    controls: Res<Controls>,
    time: Res<Time<Virtual>>,
    mut commands: Commands,
    mut hopper: ResMut<Hopper>,
  ) {
    if time.is_paused() {
      return;
    }

    let chute = match (controls.pointer, controls.turn) {
      (Some(pointer), _) => Self::GRID
        .cell(Vec2::new(pointer.x.clamp(-Self::REACH, Self::REACH), 0.0))
        .map_or(hopper.chute, |cell| cell.x),
      (None, Some(Direction::Left)) => (hopper.chute - 1).max(0),
      (None, Some(Direction::Right)) => {
        (hopper.chute + 1).min(Self::GRID.columns - 1)
      }
      _ => hopper.chute,
    };

    if hopper.chute != chute {
      hopper.chute = chute;
      commands.spawn(Sound::Blip);
    }

    if hopper.queue.len() > 1 {
      match controls.turn {
        Some(Direction::Up) => {
          hopper.queue.rotate_left(1);
          commands.spawn(Sound::Blip);
        }
        Some(Direction::Down) => {
          hopper.queue.rotate_right(1);
          commands.spawn(Sound::Blip);
        }
        _ => {}
      }
    }

    if controls.tap && balls.is_empty() {
      hopper.armed = true;
    }
  }

  pub(crate) fn tick(
    balls: Query<(), With<Ball>>,
    skin: Res<Skin>,
    time: Res<Time>,
    mut clock: ResMut<Clock>,
    mut commands: Commands,
    mut hopper: ResMut<Hopper>,
    mut round: ResMut<Round>,
  ) {
    if !balls.is_empty() {
      return;
    }

    let expired = clock.0.tick(time.delta()).is_finished();

    if !(hopper.armed || expired) {
      return;
    }

    let Some(ink) = hopper.queue.pop_front() else {
      return;
    };

    hopper.armed = false;
    round.drops += 1;
    clock.0 = Timer::new(round.limit(), TimerMode::Once);

    let cell = I16Vec2::new(hopper.chute * 2 + 1, 0);

    commands.spawn((
      Ball { cell, ink },
      Glide {
        speed: Ball::SPEED,
        target: Board::perch(cell),
      },
      Sprite::from_image(skin.ball(ink)),
      Transform::from_translation(Self::spout(hopper.chute).extend(5.0)),
    ));

    commands.spawn(Sound::Slide);
  }
}

impl Default for Hopper {
  fn default() -> Self {
    Self {
      armed: false,
      chute: Self::GRID.columns / 2,
      dealt: Self::QUEUE,
      queue: Self::SCRIPT.into_iter().take(Self::QUEUE).collect(),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  const FLYING: Ball = Ball {
    cell: I16Vec2::ZERO,
    ink: Ink::Gold,
  };

  #[test]
  fn draw() {
    let mut world = World::new();

    let skin = Skin::new(&mut Assets::<Image>::default()).unwrap();

    let expected = [skin.ball(Ink::Aqua), skin.ball(Ink::Cherry)];

    world.insert_resource(skin);

    world.insert_resource(Hopper {
      chute: 4,
      ..default()
    });

    let funnel = world
      .spawn((
        Funnel,
        Glide {
          speed: 1.0,
          target: Vec2::ZERO,
        },
      ))
      .id();

    let previews =
      [0, 2].map(|index| world.spawn((Preview(index), Sprite::default())).id());

    world.run_system_once(Hopper::draw).unwrap();

    assert_eq!(
      (
        world.get::<Glide>(funnel).unwrap().target,
        previews.map(|preview| world
          .get::<Sprite>(preview)
          .unwrap()
          .image
          .clone()),
      ),
      (Vec2::new(80.0, 86.0), expected),
    );
  }

  #[test]
  fn refill() {
    #[track_caller]
    fn case(queue: &[Ink], dealt: usize, expected: (&[Ink], usize)) {
      let mut world = World::new();

      world.insert_resource(Hopper {
        dealt,
        queue: queue.iter().copied().collect(),
        ..default()
      });

      world.insert_resource(Rng::new(49));

      world.run_system_once(Hopper::refill).unwrap();

      let hopper = world.resource::<Hopper>();

      assert_eq!(
        (
          hopper.queue.iter().copied().collect::<Vec<Ink>>(),
          hopper.dealt
        ),
        (expected.0.to_vec(), expected.1),
      );
    }

    case(&[Ink::Gold; 4], 4, (&[Ink::Gold; 4], 4));
    case(&[], 4, (&[Ink::Cherry], 5));
    case(&[Ink::Gold], 7, (&[Ink::Gold, Ink::Gold], 8));
    case(&[], 8, (&[Ink::Gold], 9));
  }

  #[test]
  fn steer() {
    #[track_caller]
    fn case(
      controls: Controls,
      chute: i16,
      busy: (bool, bool),
      expected: (i16, [Ink; 4], bool),
      cues: &[Sound],
    ) {
      let mut world = World::new();

      let mut time = Time::<Virtual>::default();

      if busy.1 {
        time.pause();
      }

      world.insert_resource(Hopper { chute, ..default() });
      world.insert_resource(controls);
      world.insert_resource(time);

      if busy.0 {
        world.spawn(FLYING);
      }

      world.run_system_once(Hopper::steer).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      let hopper = world.resource::<Hopper>();

      assert_eq!(
        (
          hopper.chute,
          hopper.queue.iter().copied().collect::<Vec<Ink>>(),
          hopper.armed,
        ),
        (expected.0, expected.1.to_vec(), expected.2),
      );
    }

    let queue = [Ink::Aqua, Ink::Gold, Ink::Cherry, Ink::Aqua];

    let turn = |turn| Controls {
      turn: Some(turn),
      ..default()
    };

    let point = |x, turn| Controls {
      pointer: Some(Vec2::new(x, -50.0)),
      turn,
      ..default()
    };

    let tap = || Controls {
      tap: true,
      ..default()
    };

    case(
      Controls::default(),
      2,
      (false, false),
      (2, queue, false),
      &[],
    );
    case(
      turn(Direction::Left),
      2,
      (false, false),
      (1, queue, false),
      &[Sound::Blip],
    );
    case(
      turn(Direction::Left),
      0,
      (false, false),
      (0, queue, false),
      &[],
    );
    case(
      turn(Direction::Right),
      2,
      (false, false),
      (3, queue, false),
      &[Sound::Blip],
    );
    case(
      turn(Direction::Right),
      4,
      (false, false),
      (4, queue, false),
      &[],
    );
    case(
      turn(Direction::Left),
      2,
      (false, true),
      (2, queue, false),
      &[],
    );
    case(
      point(75.0, None),
      2,
      (false, false),
      (4, queue, false),
      &[Sound::Blip],
    );
    case(
      point(-500.0, None),
      2,
      (false, false),
      (0, queue, false),
      &[Sound::Blip],
    );

    case(
      point(0.0, Some(Direction::Left)),
      2,
      (false, false),
      (2, queue, false),
      &[],
    );

    case(
      turn(Direction::Up),
      2,
      (false, false),
      (2, [Ink::Gold, Ink::Cherry, Ink::Aqua, Ink::Aqua], false),
      &[Sound::Blip],
    );

    case(
      turn(Direction::Down),
      2,
      (false, false),
      (2, [Ink::Aqua, Ink::Aqua, Ink::Gold, Ink::Cherry], false),
      &[Sound::Blip],
    );

    case(tap(), 2, (false, false), (2, queue, true), &[]);
    case(tap(), 2, (true, false), (2, queue, false), &[]);
    case(tap(), 2, (false, true), (2, queue, false), &[]);
  }

  #[test]
  fn tick() {
    #[track_caller]
    fn case(
      armed: bool,
      elapsed: u64,
      flying: bool,
      spawned: &[(Ball, Glide, Vec3)],
      expected: (u32, usize, f32, bool),
      cues: &[Sound],
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(Hopper {
        armed,
        chute: 3,
        ..default()
      });

      world.insert_resource(time);
      world.init_resource::<Clock>();
      world.init_resource::<Round>();
      world.init_resource::<Skin>();

      if flying {
        world.spawn(FLYING);
      }

      world.run_system_once(Hopper::tick).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      let actual = world
        .query::<(&Ball, &Glide, &Transform)>()
        .iter(&world)
        .map(|(ball, glide, transform)| (*ball, *glide, transform.translation))
        .collect::<Vec<(Ball, Glide, Vec3)>>();

      let hopper = world.resource::<Hopper>();

      assert_eq!(
        (
          actual.as_slice(),
          world.resource::<Round>().drops,
          hopper.queue.len(),
          world.resource::<Clock>().0.elapsed_secs(),
          hopper.armed,
        ),
        (spawned, expected.0, expected.1, expected.2, expected.3),
      );
    }

    let dropped = [(
      Ball {
        cell: I16Vec2::new(7, 0),
        ink: Ink::Aqua,
      },
      Glide {
        speed: 150.0,
        target: Vec2::new(40.0, 66.0),
      },
      Vec3::new(40.0, 86.0, 5.0),
    )];

    case(false, 1000, false, &[], (0, 4, 1.0, false), &[]);
    case(
      true,
      1000,
      false,
      &dropped,
      (1, 3, 0.0, false),
      &[Sound::Slide],
    );
    case(
      false,
      6000,
      false,
      &dropped,
      (1, 3, 0.0, false),
      &[Sound::Slide],
    );
    case(true, 1000, true, &[], (0, 4, 0.0, true), &[]);
  }
}
