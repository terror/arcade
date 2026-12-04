use super::*;

#[derive(Debug, Default, PartialEq, Resource)]
pub(crate) struct Coach {
  armed: bool,
  baseline: Option<String>,
  clock: f32,
  echo: Option<Direction>,
  latched: bool,
  progress: Option<(u32, u32)>,
  reach: f32,
  retry: bool,
  pub(crate) stage: Stage,
  target: Option<Vec2>,
  tries: u8,
}

impl Coach {
  const BEAT: f32 = 0.35;

  const CAPS: Vec2 = Vec2::new(-124.0, 0.0);

  const CHEER: f32 = 0.9;

  const GRACE: f32 = 1.5;

  const HEIGHT: u16 = 26;

  const HORIZON: f32 = 40.0;

  const PATIENCE: f32 = 15.0;

  const PRAISE: &str = "NICE!";

  const REACH: f32 = 8.0;

  const READY: &str = "YOU'RE READY!";

  const RETRY: &str = "TRY AGAIN!";

  const SKIP: &str = "ESC SKIPS";

  const TEXT: f32 = 24.0;

  const TRIES: u8 = 2;

  fn ask(&mut self, time: &mut Time<Virtual>) {
    self.armed = false;
    self.clock = 0.0;
    self.echo = None;
    self.latched = false;
    self.stage = Stage::Ask;

    time.pause();
  }

  fn attempt(&mut self, lesson: &Lesson, status: &Status) {
    self.baseline = lesson
      .goal
      .key()
      .and_then(|key| status.get(key))
      .map(Into::into);

    self.clock = 0.0;
    self.progress = lesson.goal.progress(status, self.baseline.as_deref());
    self.stage = Stage::Try;
  }

  fn cheer(&mut self, index: usize, save: &mut Save) {
    save.set("lesson", index + 1);

    *self = Self {
      reach: self.reach,
      stage: Stage::Praise,
      target: self.target,
      ..default()
    };
  }

  pub(crate) fn close(
    mut coach: ResMut<Coach>,
    mut time: ResMut<Time<Virtual>>,
  ) {
    coach.stage = Stage::Idle;

    time.unpause();
  }

  pub(crate) fn draw(
    cards: Query<Entity, With<Card>>,
    coach: Res<Coach>,
    game: Res<Game>,
    save: Res<Save>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<Stage>,
  ) -> Result<(), BevyError> {
    let index = Self::index(&save);

    if coach.stage == Stage::Praise && *last != Stage::Praise {
      commands.spawn(if index < game.lessons.len() {
        Sound::Chime
      } else {
        Sound::Fanfare
      });
    }

    *last = coach.stage;

    for card in &cards {
      commands.entity(card).despawn();
    }

    let lesson = game
      .lessons
      .get(index)
      .filter(|_| matches!(coach.stage, Stage::Ask | Stage::Try));

    let (text, ink) = match (coach.stage, lesson) {
      (Stage::Praise, _) if index < game.lessons.len() => {
        (Self::PRAISE.into(), Ink::Gold)
      }
      (Stage::Praise, _) => (Self::READY.into(), Ink::Gold),
      (_, Some(lesson)) => (
        match coach.progress {
          Some((gained, target)) if target > 1 => {
            format!("{} {gained}/{target}", lesson.text)
          }
          _ => lesson.text.into(),
        },
        Ink::Bone,
      ),
      _ => return Ok(()),
    };

    let below = coach.target.is_some_and(|target| target.y > Self::HORIZON);

    let mut strip = Bitmap::new(Screen::WIDTH, Self::HEIGHT);

    strip.fill(0, 0, Screen::WIDTH, Self::HEIGHT, Ink::Void);

    strip.fill(
      0,
      if below { 0 } else { Self::HEIGHT - 1 },
      Screen::WIDTH,
      1,
      Ink::Slate,
    );

    let count = u16::try_from(game.lessons.len())?;

    let done = u16::try_from(index)?;

    let left = 184 - (count * 8).saturating_sub(4) / 2;

    for pip in 0..count {
      let ink = if pip < done {
        Ink::Gold
      } else if pip == done && lesson.is_some() {
        Ink::Bone
      } else {
        Ink::Slate
      };

      strip.fill(left + pip * 8, 17, 4, 4, ink);
    }

    let hint = match coach.stage {
      Stage::Ask if coach.retry => Some((Self::RETRY, Ink::Ember)),
      Stage::Ask => Some((Self::SKIP, Ink::Slate)),
      _ => None,
    };

    let caps = lesson
      .map_or_default(|lesson| lesson.cue.caps())
      .into_iter()
      .flat_map(|cap| [false, true].map(|lit| (cap, lit)))
      .map(|(cap, lit)| {
        Ok((
          Keycap { cap, lit },
          cap.bitmap(lit)?.sprite(&mut images),
          Transform::from_translation((Self::CAPS + cap.offset()).extend(1.0)),
          if lit {
            Visibility::Hidden
          } else {
            Visibility::Inherited
          },
        ))
      })
      .collect::<Result<Vec<(Keycap, Sprite, Transform, Visibility)>>>()?;

    let rise = (f32::from(Screen::HEIGHT) - f32::from(Self::HEIGHT)) / 2.0;

    commands
      .spawn((
        Card,
        strip.sprite(&mut images),
        Transform::from_xyz(0.0, if below { -rise } else { rise }, 10.0),
      ))
      .with_children(|strip| {
        strip.spawn((
          Label::new(text, ink, 1),
          Transform::from_xyz(Self::TEXT, 4.0, 1.0),
        ));

        if let Some((hint, ink)) = hint {
          strip.spawn((
            Label::new(hint, ink, 1),
            Transform::from_xyz(124.0, -6.0, 1.0),
          ));
        }

        for cap in caps {
          strip.spawn(cap);
        }
      });

    if let Some(target) = coach.target.filter(|_| lesson.is_some()) {
      let mut chevron = Bitmap::new(7, 4);

      for row in 0..4 {
        chevron.fill(
          row,
          if below { 3 - row } else { row },
          7 - 2 * row,
          1,
          Ink::Gold,
        );
      }

      commands.spawn((
        Card,
        Pointer { below },
        chevron.sprite(&mut images),
        Transform::from_translation(target.extend(11.0)),
      ));
    }

    Ok(())
  }

  pub(crate) fn guide(
    game: Res<Game>,
    real: Res<Time<Real>>,
    status: Res<Status>,
    mut coach: ResMut<Coach>,
    mut controls: ResMut<Controls>,
    mut save: ResMut<Save>,
    mut time: ResMut<Time<Virtual>>,
  ) {
    let index = Self::index(&save);

    if coach.stage == Stage::Praise {
      let clock = coach.clock + real.delta_secs();

      if clock >= Self::CHEER {
        coach.clock = 0.0;

        coach.stage = if index < game.lessons.len() {
          Stage::Wait
        } else {
          Stage::Idle
        };
      } else {
        coach.bypass_change_detection().clock = clock;
      }

      return;
    }

    let Some(lesson) = game.lessons.get(index) else {
      return;
    };

    if coach.stage != Stage::Idle && coach.tries > Self::TRIES {
      save.set("lesson", index + 1);

      *coach = Coach {
        stage: Stage::Wait,
        ..default()
      };

      return;
    }

    match coach.stage {
      Stage::Ask => {
        if controls.pause {
          *controls = Controls::default();

          save.set("lesson", game.lessons.len());

          coach.stage = Stage::Idle;

          time.unpause();

          return;
        }

        let clock = coach.clock + real.delta_secs();

        let used = lesson.cue.used(&controls);

        let armed = coach.armed || !used || clock >= Self::GRACE;

        let echo = if armed && used {
          lesson.cue.echo(&controls).or(coach.echo)
        } else {
          coach.echo
        };

        let latched =
          lesson.cue.latches() && (coach.latched || (armed && used));

        if armed && (used || latched) && clock >= Self::BEAT {
          lesson.cue.replay(&mut controls, echo);

          time.unpause();

          coach.attempt(lesson, &status);

          if lesson.goal == Goal::Used {
            coach.cheer(index, &mut save);
          }
        } else {
          *controls = Controls::default();

          let coach = coach.bypass_change_detection();

          coach.armed = armed;
          coach.clock = clock;
          coach.echo = echo;
          coach.latched = latched;
        }
      }
      Stage::Idle | Stage::Praise => {}
      Stage::Try => {
        let clock = coach.clock + time.delta_secs();

        let progress = lesson.goal.progress(&status, coach.baseline.as_deref());

        if lesson.goal.met(&status, coach.baseline.as_deref(), clock) {
          coach.cheer(index, &mut save);
        } else if clock < Self::PATIENCE {
          if coach.progress != progress {
            coach.progress = progress;
          }

          coach.bypass_change_detection().clock = clock;
        } else {
          coach.clock = 0.0;
          coach.stage = Stage::Wait;
          coach.tries += 1;
        }
      }
      Stage::Wait => {
        if lesson.spot.is_empty() || coach.target.is_some() {
          if lesson.cue == Cue::Watch {
            coach.attempt(lesson, &status);
          } else {
            coach.ask(&mut time);
          }
        }
      }
    }
  }

  fn index(save: &Save) -> usize {
    usize::try_from(save.number("lesson")).unwrap_or(usize::MAX)
  }

  pub(crate) fn open(
    game: Res<Game>,
    save: Res<Save>,
    mut coach: ResMut<Coach>,
  ) {
    *coach = Coach {
      retry: coach.retry,
      stage: if Self::index(&save) < game.lessons.len() {
        Stage::Wait
      } else {
        Stage::Idle
      },
      tries: coach.tries,
      ..default()
    };
  }

  pub(crate) fn point(
    coach: Res<Coach>,
    time: Res<Time<Real>>,
    mut pointers: Query<(&Pointer, &mut Transform)>,
  ) {
    let Some(target) = coach.target else {
      return;
    };

    let bob = if time.elapsed_secs() % 0.6 < 0.3 {
      0.0
    } else {
      2.0
    };

    let lift = coach.reach + 6.0 + bob;

    for (pointer, mut transform) in &mut pointers {
      transform.translation = (target
        + Vec2::new(0.0, if pointer.below { -lift } else { lift }))
      .extend(11.0);
    }
  }

  pub(crate) fn press(
    coach: Res<Coach>,
    controls: Res<Controls>,
    time: Res<Time<Real>>,
    mut keycaps: Query<(&Keycap, &mut Visibility)>,
  ) {
    let blink = time.elapsed_secs() % 0.6 < 0.3;

    for (keycap, mut visibility) in &mut keycaps {
      let lit = if coach.stage == Stage::Ask {
        blink
      } else {
        keycap.cap.pressed(&controls)
      };

      visibility.set_if_neq(if lit == keycap.lit {
        Visibility::Inherited
      } else {
        Visibility::Hidden
      });
    }
  }

  pub(crate) fn report(
    coach: Res<Coach>,
    game: Res<Game>,
    save: Res<Save>,
    mut status: ResMut<Status>,
  ) {
    let index = Self::index(&save);

    status.set("coach", coach.stage);

    status.set(
      "lesson",
      if index < game.lessons.len() {
        (index + 1).to_string()
      } else {
        String::new()
      },
    );
  }

  pub(crate) fn rescue(
    mut coach: ResMut<Coach>,
    mut next: ResMut<NextState<Phase>>,
  ) {
    if coach.stage != Stage::Idle
      && matches!(
        *next,
        NextState::Pending(Phase::Over)
          | NextState::PendingIfDifferent(Phase::Over)
      )
    {
      coach.retry = true;
      coach.tries += 1;

      next.set(Phase::Playing);
    }
  }

  pub(crate) fn seek(
    game: Res<Game>,
    images: Res<Assets<Image>>,
    readouts: Query<(&Readout, &GlobalTransform)>,
    save: Res<Save>,
    spots: Query<(&Spot, &GlobalTransform, Option<&Sprite>)>,
    mut coach: ResMut<Coach>,
  ) {
    let name = game
      .lessons
      .get(Self::index(&save))
      .map_or("", |lesson| lesson.spot);

    let anchor = coach.target.unwrap_or_default();

    let found = spots
      .iter()
      .filter(|(spot, ..)| !name.is_empty() && spot.0 == name)
      .map(|(_, transform, sprite)| {
        (
          transform.translation().truncate(),
          sprite
            .and_then(|sprite| {
              sprite
                .custom_size
                .or_else(|| images.get(&sprite.image).map(Image::size_f32))
            })
            .map_or(Self::REACH, |size| size.y / 2.0),
        )
      })
      .min_by(|a, b| a.0.distance(anchor).total_cmp(&b.0.distance(anchor)))
      .or_else(|| {
        readouts
          .iter()
          .find(|(readout, _)| !name.is_empty() && readout.key() == name)
          .map(|(_, transform)| (transform.translation().truncate(), 4.0))
      });

    let (target, reach) =
      found.map_or((None, 0.0), |(target, reach)| (Some(target), reach));

    let side =
      |target: Option<Vec2>| target.map(|target| target.y > Self::HORIZON);

    let coach = if side(coach.target) == side(target) {
      coach.bypass_change_detection()
    } else {
      coach.into_inner()
    };

    coach.reach = reach;
    coach.target = target;
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    bevy::{ecs::system::RunSystemOnce, state::app::StatesPlugin},
  };

  const GAME: Game = Game {
    controls: &[],
    cover: || Bitmap::parse("0"),
    description: "foo",
    lessons: &[
      Lesson {
        cue: Cue::Tap,
        goal: Goal::Gain("bar", 2),
        spot: "",
        text: "BAZ",
      },
      Lesson {
        cue: Cue::Watch,
        goal: Goal::Wait(1.0),
        spot: "bob",
        text: "BOB",
      },
    ],
    name: "Foo",
    plugin: |_| {},
    slug: "foo",
  };

  fn world() -> World {
    let mut world = World::new();

    let mut real = Time::<Real>::default();
    real.advance_by(Duration::from_millis(500));

    let mut time = Time::<Virtual>::default();
    time.advance_by(Duration::from_millis(500));

    world.insert_resource(GAME);
    world.insert_resource(real);
    world.insert_resource(time);
    world.init_resource::<Assets<Image>>();
    world.init_resource::<Coach>();
    world.init_resource::<Controls>();
    world.init_resource::<Save>();
    world.init_resource::<Status>();

    world.run_system_once(Coach::open).unwrap();

    world
  }

  #[test]
  fn close() {
    let mut world = world();

    world.resource_mut::<Time<Virtual>>().pause();

    world.run_system_once(Coach::close).unwrap();

    assert_eq!(
      (
        world.resource::<Coach>().stage,
        world.resource::<Time<Virtual>>().is_paused(),
      ),
      (Stage::Idle, false),
    );
  }

  #[test]
  fn draw() {
    #[track_caller]
    fn case(
      coach: Coach,
      lesson: u32,
      expected: (&[&str], usize, usize, &[Sound]),
    ) {
      let mut world = world();

      world.resource_mut::<Save>().set("lesson", lesson);
      world.insert_resource(coach);
      world.spawn(Card);

      world
        .run_system_once(Coach::draw.map(Result::unwrap))
        .unwrap();

      let mut labels = world
        .query::<&Label>()
        .iter(&world)
        .map(|label| label.text.clone())
        .collect::<Vec<String>>();

      labels.sort();

      assert_eq!(
        (
          labels
            .iter()
            .map(String::as_str)
            .collect::<Vec<&str>>()
            .as_slice(),
          world.query::<&Keycap>().iter(&world).count(),
          world.query::<&Pointer>().iter(&world).count(),
          world
            .query::<&Sound>()
            .iter(&world)
            .copied()
            .collect::<Vec<Sound>>()
            .as_slice(),
        ),
        expected,
      );
    }

    case(Coach::default(), 0, (&[], 0, 0, &[]));

    case(
      Coach {
        stage: Stage::Ask,
        ..default()
      },
      0,
      (&["BAZ", "ESC SKIPS"], 2, 0, &[]),
    );

    case(
      Coach {
        progress: Some((1, 2)),
        retry: true,
        stage: Stage::Try,
        target: Some(Vec2::ZERO),
        ..default()
      },
      0,
      (&["BAZ 1/2"], 2, 1, &[]),
    );

    case(
      Coach {
        retry: true,
        stage: Stage::Ask,
        ..default()
      },
      1,
      (&["BOB", "TRY AGAIN!"], 0, 0, &[]),
    );

    case(
      Coach {
        stage: Stage::Praise,
        ..default()
      },
      1,
      (&["NICE!"], 0, 0, &[Sound::Chime]),
    );

    case(
      Coach {
        stage: Stage::Praise,
        ..default()
      },
      2,
      (&["YOU'RE READY!"], 0, 0, &[Sound::Fanfare]),
    );
  }

  #[test]
  fn guide() {
    #[track_caller]
    fn case(
      world: &mut World,
      controls: Controls,
      expected: (Stage, u32, bool, bool),
    ) {
      world.insert_resource(controls);

      world.run_system_once(Coach::guide).unwrap();

      assert_eq!(
        (
          world.resource::<Coach>().stage,
          world.resource::<Save>().number("lesson"),
          world.resource::<Time<Virtual>>().is_paused(),
          *world.resource::<Controls>() == Controls::default(),
        ),
        expected,
      );
    }

    let tap = || Controls {
      tap: true,
      ..default()
    };

    let mut world = world();

    case(&mut world, tap(), (Stage::Ask, 0, true, false));
    case(&mut world, tap(), (Stage::Ask, 0, true, true));
    case(&mut world, default(), (Stage::Ask, 0, true, true));
    case(&mut world, tap(), (Stage::Try, 0, false, false));

    world.resource_mut::<Status>().set("bar", 1);

    case(&mut world, default(), (Stage::Try, 0, false, true));

    assert_eq!(world.resource::<Coach>().progress, Some((1, 2)));

    world.resource_mut::<Coach>().clock = Coach::PATIENCE;

    case(&mut world, default(), (Stage::Wait, 0, false, true));
    case(&mut world, default(), (Stage::Ask, 0, true, true));
    case(&mut world, default(), (Stage::Ask, 0, true, true));
    case(&mut world, tap(), (Stage::Try, 0, false, false));

    world.resource_mut::<Status>().set("bar", 3);

    case(&mut world, default(), (Stage::Praise, 1, false, true));
    case(&mut world, default(), (Stage::Praise, 1, false, true));
    case(&mut world, default(), (Stage::Wait, 1, false, true));
    case(&mut world, default(), (Stage::Wait, 1, false, true));

    world.resource_mut::<Coach>().target = Some(Vec2::ZERO);

    case(&mut world, default(), (Stage::Try, 1, false, true));
    case(&mut world, default(), (Stage::Try, 1, false, true));
    case(&mut world, default(), (Stage::Praise, 2, false, true));
    case(&mut world, default(), (Stage::Praise, 2, false, true));
    case(&mut world, default(), (Stage::Idle, 2, false, true));
  }

  #[test]
  fn guide_gives_up() {
    let mut world = world();

    world.insert_resource(Coach {
      clock: Coach::PATIENCE,
      stage: Stage::Try,
      tries: Coach::TRIES,
      ..default()
    });

    world.run_system_once(Coach::guide).unwrap();
    world.run_system_once(Coach::guide).unwrap();

    assert_eq!(
      (
        world.resource::<Coach>(),
        world.resource::<Save>().number("lesson"),
      ),
      (
        &Coach {
          stage: Stage::Wait,
          ..default()
        },
        1,
      ),
    );
  }

  #[test]
  fn guide_replays_early_presses() {
    let mut world = world();

    world
      .resource_mut::<Time<Real>>()
      .advance_by(Duration::from_millis(200));

    world.insert_resource(Coach {
      armed: true,
      stage: Stage::Ask,
      ..default()
    });

    world.insert_resource(Controls {
      tap: true,
      ..default()
    });

    world.run_system_once(Coach::guide).unwrap();

    assert_eq!(
      (
        world.resource::<Coach>().stage,
        world.resource::<Controls>(),
      ),
      (Stage::Ask, &Controls::default()),
    );

    world.run_system_once(Coach::guide).unwrap();

    assert_eq!(
      (
        world.resource::<Coach>().stage,
        world.resource::<Controls>(),
      ),
      (
        Stage::Try,
        &Controls {
          tap: true,
          ..default()
        },
      ),
    );
  }

  #[test]
  fn guide_skips() {
    let mut world = world();

    world.insert_resource(Coach {
      stage: Stage::Ask,
      ..default()
    });

    world.insert_resource(Controls {
      pause: true,
      ..default()
    });

    world.resource_mut::<Time<Virtual>>().pause();

    world.run_system_once(Coach::guide).unwrap();

    assert_eq!(
      (
        world.resource::<Coach>().stage,
        world.resource::<Save>().number("lesson"),
        world.resource::<Time<Virtual>>().is_paused(),
        world.resource::<Controls>(),
      ),
      (Stage::Idle, 2, false, &Controls::default()),
    );
  }

  #[test]
  fn open() {
    #[track_caller]
    fn case(lesson: u32, expected: Stage) {
      let mut world = world();

      world.resource_mut::<Save>().set("lesson", lesson);

      world.insert_resource(Coach {
        retry: true,
        tries: 1,
        ..default()
      });

      world.run_system_once(Coach::open).unwrap();

      assert_eq!(
        world.resource::<Coach>(),
        &Coach {
          retry: true,
          stage: expected,
          tries: 1,
          ..default()
        },
      );
    }

    case(1, Stage::Wait);
    case(2, Stage::Idle);
  }

  #[test]
  fn point() {
    #[track_caller]
    fn case(below: bool, expected: Vec3) {
      let mut world = world();

      world.insert_resource(Coach {
        reach: 4.0,
        target: Some(Vec2::new(1.0, 2.0)),
        ..default()
      });

      let pointer = world.spawn((Pointer { below }, Transform::default())).id();

      world.run_system_once(Coach::point).unwrap();

      assert_eq!(
        world.get::<Transform>(pointer).unwrap().translation,
        expected,
      );
    }

    case(false, Vec3::new(1.0, 14.0, 11.0));
    case(true, Vec3::new(1.0, -10.0, 11.0));
  }

  #[test]
  fn press() {
    #[track_caller]
    fn case(stage: Stage, held: bool, expected: [Visibility; 2]) {
      let mut world = world();

      world.insert_resource(Coach { stage, ..default() });

      world.insert_resource(Controls { held, ..default() });

      let keycaps = [false, true].map(|lit| {
        world
          .spawn((
            Keycap {
              cap: Cap::Space,
              lit,
            },
            Visibility::default(),
          ))
          .id()
      });

      world.run_system_once(Coach::press).unwrap();

      assert_eq!(
        keycaps.map(|keycap| *world.get::<Visibility>(keycap).unwrap()),
        expected,
      );
    }

    case(
      Stage::Try,
      false,
      [Visibility::Inherited, Visibility::Hidden],
    );
    case(
      Stage::Try,
      true,
      [Visibility::Hidden, Visibility::Inherited],
    );
    case(
      Stage::Ask,
      true,
      [Visibility::Inherited, Visibility::Hidden],
    );
  }

  #[test]
  fn report() {
    #[track_caller]
    fn case(lesson: u32, expected: (Option<&str>, Option<&str>)) {
      let mut world = world();

      world.resource_mut::<Save>().set("lesson", lesson);

      world.run_system_once(Coach::report).unwrap();

      let status = world.resource::<Status>();

      assert_eq!((status.get("coach"), status.get("lesson")), expected);
    }

    case(1, (Some("wait"), Some("2")));
    case(2, (Some("wait"), Some("")));
  }

  #[test]
  fn rescue() {
    #[track_caller]
    fn case(stage: Stage, expected: (Phase, bool, u8)) {
      let mut app = App::new();

      app
        .add_plugins((MinimalPlugins, StatesPlugin))
        .insert_state(Phase::Playing)
        .insert_resource(Coach { stage, ..default() })
        .add_systems(PreUpdate, Coach::rescue);

      app.update();

      app
        .world_mut()
        .resource_mut::<NextState<Phase>>()
        .set(Phase::Over);

      app.update();

      assert_eq!(
        (
          *app.world().resource::<State<Phase>>().get(),
          app.world().resource::<Coach>().retry,
          app.world().resource::<Coach>().tries,
        ),
        expected,
      );
    }

    case(Stage::Wait, (Phase::Playing, true, 1));
    case(Stage::Idle, (Phase::Over, false, 0));
  }

  #[test]
  fn seek() {
    #[track_caller]
    fn case(lesson: u32, expected: (Option<Vec2>, f32)) {
      let mut world = world();

      world.resource_mut::<Save>().set("lesson", lesson);

      world.spawn((
        GlobalTransform::from_xyz(3.0, 4.0, 0.0),
        Spot("bob"),
        Sprite::from_color(Ink::Gold, Vec2::new(10.0, 20.0)),
      ));

      let sprite =
        Bitmap::new(4, 6).sprite(&mut world.resource_mut::<Assets<Image>>());

      world.spawn((
        GlobalTransform::from_xyz(-70.0, 0.0, 0.0),
        Spot("foo"),
        sprite,
      ));

      world.spawn((GlobalTransform::from_xyz(9.0, 9.0, 0.0), Spot("bob")));

      world.spawn((
        GlobalTransform::from_xyz(5.0, 6.0, 0.0),
        Readout::bundle("FOO", "bar", 1, Ink::Bone),
      ));

      world.run_system_once(Coach::seek).unwrap();

      let coach = world.resource::<Coach>();

      assert_eq!((coach.target, coach.reach), expected);
    }

    case(0, (None, 0.0));
    case(1, (Some(Vec2::new(3.0, 4.0)), 10.0));
  }

  #[test]
  fn seek_falls_back_to_readouts() {
    let mut world = world();

    world.resource_mut::<Save>().set("lesson", 1);

    world.spawn((
      GlobalTransform::from_xyz(5.0, 6.0, 0.0),
      Readout::bundle("FOO", "bob", 1, Ink::Bone),
    ));

    world.run_system_once(Coach::seek).unwrap();

    let coach = world.resource::<Coach>();

    assert_eq!(
      (coach.target, coach.reach),
      (Some(Vec2::new(5.0, 6.0)), 4.0)
    );
  }
}
