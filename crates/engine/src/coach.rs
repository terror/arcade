use super::*;

#[derive(Debug, Default, PartialEq, Resource)]
pub(crate) struct Coach {
  baseline: Option<String>,
  pub(crate) card: bool,
  clock: f32,
  muted: bool,
}

impl Coach {
  const PATIENCE: f32 = 20.0;

  const SKIP: &str = "ESC SKIPS";

  pub(crate) fn draw(
    cards: Query<Entity, With<Card>>,
    coach: Res<Coach>,
    game: Res<Game>,
    save: Res<Save>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut status: ResMut<Status>,
  ) {
    let index = Self::index(&save);

    let lesson = game.lessons.get(index);

    status.set("card", coach.card);

    status.set(
      "lesson",
      lesson.map_or(String::new(), |_| (index + 1).to_string()),
    );

    for card in &cards {
      commands.entity(card).despawn();
    }

    let Some(lesson) = lesson.filter(|_| coach.card) else {
      return;
    };

    let top = if lesson.text.contains('\n') {
      11.0
    } else {
      6.0
    };

    commands
      .spawn((Card, Overlay::panel(&mut images)))
      .with_children(|panel| {
        panel.spawn((
          Label::new(
            format!("HOW TO PLAY {}/{}", index + 1, game.lessons.len()),
            Ink::Gold,
            1,
          ),
          Transform::from_xyz(0.0, 26.0, 1.0),
        ));

        for (row, line) in (0_u8..).zip(lesson.text.lines()) {
          panel.spawn((
            Label::new(line, Ink::Bone, 1),
            Transform::from_xyz(0.0, top - 10.0 * f32::from(row), 1.0),
          ));
        }

        panel.spawn((
          Blink,
          Label::new(Overlay::PROMPT, Ink::Gold, 1),
          Transform::from_xyz(0.0, -16.0, 1.0),
        ));

        panel.spawn((
          Label::new(Self::SKIP, Ink::Slate, 1),
          Transform::from_xyz(0.0, -28.0, 1.0),
        ));
      });
  }

  pub(crate) fn guide(
    game: Res<Game>,
    status: Res<Status>,
    mut coach: ResMut<Coach>,
    mut controls: ResMut<Controls>,
    mut save: ResMut<Save>,
    mut time: ResMut<Time<Virtual>>,
  ) {
    let index = Self::index(&save);

    let Some(lesson) = game.lessons.get(index) else {
      return;
    };

    if coach.card {
      let (go, skip) = (controls.tap, controls.pause);

      *controls = Controls::default();

      if skip {
        save.set("lesson", game.lessons.len());
      }

      if go || skip {
        *coach = Coach {
          baseline: lesson
            .goal
            .key()
            .and_then(|key| status.get(key))
            .map(Into::into),
          card: false,
          clock: 0.0,
          muted: true,
        };

        time.unpause();
      }

      return;
    }

    if coach.muted {
      if controls.held {
        *controls = Controls::default();
      } else {
        coach.muted = false;
      }
    }

    let clock = coach.clock + time.delta_secs();

    coach.bypass_change_detection().clock = clock;

    if clock >= Self::PATIENCE
      || lesson.goal.met(&status, coach.baseline.as_deref(), clock)
    {
      save.set("lesson", index + 1);

      if index + 1 < game.lessons.len() {
        coach.card = true;
        time.pause();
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
    mut time: ResMut<Time<Virtual>>,
  ) {
    *coach = Coach {
      card: Self::index(&save) < game.lessons.len(),
      ..default()
    };

    if coach.card {
      time.pause();
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  const GAME: Game = Game {
    controls: &[],
    cover: || Bitmap::parse("0"),
    description: "foo",
    lessons: &[
      Lesson {
        goal: Goal::Above("bar", 1),
        text: "BAZ",
      },
      Lesson {
        goal: Goal::Wait(30.0),
        text: "BOB\nBOB",
      },
      Lesson {
        goal: Goal::Wait(30.0),
        text: "BAZ",
      },
    ],
    name: "Foo",
    plugin: |_| {},
    slug: "foo",
  };

  fn world() -> World {
    let mut world = World::new();

    world.insert_resource(GAME);
    world.init_resource::<Assets<Image>>();
    world.init_resource::<Coach>();
    world.init_resource::<Controls>();
    world.init_resource::<Save>();
    world.init_resource::<Status>();
    world.init_resource::<Time<Virtual>>();

    world.run_system_once(Coach::open).unwrap();

    world
  }

  #[test]
  fn draw() {
    #[track_caller]
    fn case(card: bool, expected: (&[&str], Option<&str>, Option<&str>)) {
      let mut world = world();

      world.resource_mut::<Save>().set("lesson", 1);
      world.resource_mut::<Coach>().card = card;
      world.spawn(Card);

      world.run_system_once(Coach::draw).unwrap();

      let mut labels = world
        .query::<(&Label, &Transform)>()
        .iter(&world)
        .map(|(label, transform)| (transform.translation.y, label.text.clone()))
        .collect::<Vec<(f32, String)>>();

      labels.sort_by(|a, b| b.0.total_cmp(&a.0));

      let cards = world.query::<&Card>().iter(&world).count();

      let status = world.resource::<Status>();

      assert_eq!(
        (
          labels
            .iter()
            .map(|(_, text)| text.as_str())
            .collect::<Vec<&str>>()
            .as_slice(),
          status.get("card"),
          status.get("lesson"),
        ),
        expected,
      );

      assert_eq!(cards, usize::from(card));
    }

    case(
      true,
      (
        &["HOW TO PLAY 2/3", "BOB", "BOB", "PRESS START", "ESC SKIPS"],
        Some("true"),
        Some("2"),
      ),
    );

    case(false, (&[], Some("false"), Some("2")));
  }

  #[test]
  fn guide() {
    #[track_caller]
    fn case(
      world: &mut World,
      controls: Controls,
      expected: (bool, bool, u32, bool, bool),
    ) {
      world.insert_resource(controls);

      world.run_system_once(Coach::guide).unwrap();

      let coach = world.resource::<Coach>();

      assert_eq!(
        (
          coach.card,
          coach.muted,
          world.resource::<Save>().number("lesson"),
          world.resource::<Time<Virtual>>().is_paused(),
          *world.resource::<Controls>() == Controls::default(),
        ),
        expected,
      );
    }

    let controls = |held, pause, tap| Controls {
      held,
      pause,
      tap,
      turn: Some(Direction::Up),
      ..default()
    };

    let mut world = world();

    case(
      &mut world,
      controls(false, false, false),
      (true, false, 0, true, true),
    );

    case(
      &mut world,
      controls(true, false, true),
      (false, true, 0, false, true),
    );

    case(
      &mut world,
      controls(true, false, false),
      (false, true, 0, false, true),
    );

    case(
      &mut world,
      controls(false, false, false),
      (false, false, 0, false, false),
    );

    world.resource_mut::<Status>().set("bar", 2);

    case(
      &mut world,
      controls(false, false, false),
      (true, false, 1, true, false),
    );

    case(
      &mut world,
      controls(false, false, true),
      (false, true, 1, false, true),
    );

    world.resource_mut::<Coach>().clock = Coach::PATIENCE;

    case(
      &mut world,
      controls(false, false, false),
      (true, false, 2, true, false),
    );

    case(
      &mut world,
      controls(false, true, false),
      (false, true, 3, false, true),
    );
  }
}
