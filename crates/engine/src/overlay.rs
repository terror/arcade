use super::*;

pub(crate) struct Overlay;

impl Overlay {
  pub(crate) const PROMPT: &str = "PRESS START";

  const RECORD: &str = "NEW BEST!";

  fn best(save: &Save) -> Option<String> {
    Some(save.number("best"))
      .filter(|best| *best > 0)
      .map(|best| format!("BEST {best}"))
  }

  pub(crate) fn over(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    outcome: Res<Outcome>,
    save: Res<Save>,
  ) {
    let record = if save.fresh {
      Some(Self::RECORD.into())
    } else {
      Self::best(&save)
    };

    commands
      .spawn((DespawnOnExit(Phase::Over), Self::panel(&mut images)))
      .with_children(|panel| {
        panel.spawn((
          Label::new(outcome.0.clone(), Ink::Bone, 2),
          Transform::from_xyz(0.0, 14.0, 1.0),
        ));

        if let Some(record) = record {
          panel.spawn((
            Label::new(record, Ink::Mist, 1),
            Transform::from_xyz(0.0, -4.0, 1.0),
          ));
        }

        panel.spawn((
          Blink,
          Label::new(Self::PROMPT, Ink::Gold, 1),
          Transform::from_xyz(0.0, -22.0, 1.0),
        ));
      });
  }

  pub(crate) fn panel(images: &mut Assets<Image>) -> impl Bundle {
    let mut bitmap = Bitmap::new(176, 72);
    bitmap.fill(0, 0, 176, 72, Ink::Slate);
    bitmap.fill(1, 1, 174, 70, Ink::Void);

    (
      Sprite::from_image(images.add(bitmap.image())),
      Transform::from_xyz(0.0, 0.0, 10.0),
    )
  }

  pub(crate) fn paused(
    coach: Res<Coach>,
    time: Res<Time<Virtual>>,
    mut query: Query<&mut Visibility, With<Paused>>,
  ) {
    let visibility = if time.is_paused() && coach.stage != Stage::Ask {
      Visibility::Inherited
    } else {
      Visibility::Hidden
    };

    for mut current in &mut query {
      current.set_if_neq(visibility);
    }
  }

  pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
  ) {
    commands.spawn((
      Paused,
      Self::panel(&mut images),
      Visibility::Hidden,
      children![(
        Label::new("PAUSED", Ink::Bone, 2),
        Transform::from_xyz(0.0, 0.0, 1.0),
      )],
    ));
  }

  pub(crate) fn title(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    game: Res<Game>,
    save: Res<Save>,
  ) {
    commands
      .spawn((DespawnOnExit(Phase::Title), Self::panel(&mut images)))
      .with_children(|panel| {
        panel.spawn((
          Label::new(game.name, Ink::Bone, 4),
          Transform::from_xyz(0.0, 12.0, 1.0),
        ));

        if let Some(best) = Self::best(&save) {
          panel.spawn((
            Label::new(best, Ink::Mist, 1),
            Transform::from_xyz(0.0, -10.0, 1.0),
          ));
        }

        panel.spawn((
          Blink,
          Label::new(Self::PROMPT, Ink::Gold, 1),
          Transform::from_xyz(0.0, -24.0, 1.0),
        ));
      });
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn labels(world: &mut World) -> Vec<String> {
    let mut labels = world
      .query::<(&Label, &Transform)>()
      .iter(world)
      .map(|(label, transform)| (transform.translation.y, label.text.clone()))
      .collect::<Vec<(f32, String)>>();

    labels.sort_by(|a, b| b.0.total_cmp(&a.0));

    labels.into_iter().map(|(_, text)| text).collect()
  }

  fn world(best: u32, fresh: bool) -> World {
    let mut world = World::new();

    let mut save = Save::default();
    save.set("best", best);
    save.fresh = fresh;

    world.insert_resource(save);
    world.insert_resource(Outcome("foo".into()));
    world.init_resource::<Assets<Image>>();

    world
  }

  #[test]
  fn over() {
    #[track_caller]
    fn case(best: u32, fresh: bool, expected: &[&str]) {
      let mut world = world(best, fresh);
      world.run_system_once(Overlay::over).unwrap();
      assert_eq!(labels(&mut world), expected);
    }

    case(0, false, &["foo", "PRESS START"]);
    case(50, false, &["foo", "BEST 50", "PRESS START"]);
    case(50, true, &["foo", "NEW BEST!", "PRESS START"]);
  }

  #[test]
  fn paused() {
    #[track_caller]
    fn case(stage: Stage, paused: bool, expected: Visibility) {
      let mut world = World::new();

      let mut time = Time::<Virtual>::default();

      if paused {
        time.pause();
      }

      let mut coach = Coach::default();
      coach.stage = stage;

      world.insert_resource(coach);
      world.insert_resource(time);

      let panel = world.spawn((Paused, Visibility::Visible)).id();

      world.run_system_once(Overlay::paused).unwrap();

      assert_eq!(*world.get::<Visibility>(panel).unwrap(), expected);
    }

    case(Stage::Idle, false, Visibility::Hidden);
    case(Stage::Try, true, Visibility::Inherited);
    case(Stage::Ask, true, Visibility::Hidden);
  }

  #[test]
  fn title() {
    #[track_caller]
    fn case(best: u32, expected: &[&str]) {
      let mut world = world(best, false);

      world.insert_resource(Game {
        controls: &[],
        cover: || Bitmap::parse("0"),
        description: "bar",
        lessons: &[],
        name: "Baz",
        plugin: |_| {},
        slug: "baz",
      });

      world.run_system_once(Overlay::title).unwrap();

      assert_eq!(labels(&mut world), expected);
    }

    case(0, &["Baz", "PRESS START"]);
    case(50, &["Baz", "BEST 50", "PRESS START"]);
  }
}
