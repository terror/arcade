use super::*;

pub(crate) struct Overlay;

impl Overlay {
  const PROMPT: &str = "PRESS START";

  pub(crate) fn over(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    outcome: Res<Outcome>,
  ) {
    commands.spawn((
      DespawnOnExit(Phase::Over),
      Self::panel(&mut images),
      children![
        (
          Label::new(outcome.0.clone(), Ink::Bone, 2),
          Transform::from_xyz(0.0, 12.0, 1.0),
        ),
        (
          Blink,
          Label::new(Self::PROMPT, Ink::Gold, 1),
          Transform::from_xyz(0.0, -16.0, 1.0),
        ),
      ],
    ));
  }

  fn panel(images: &mut Assets<Image>) -> impl Bundle {
    let mut bitmap = Bitmap::new(176, 72);
    bitmap.fill(0, 0, 176, 72, Ink::Slate);
    bitmap.fill(1, 1, 174, 70, Ink::Void);

    (
      Sprite::from_image(images.add(bitmap.image())),
      Transform::from_xyz(0.0, 0.0, 10.0),
    )
  }

  pub(crate) fn paused(
    time: Res<Time<Virtual>>,
    mut query: Query<&mut Visibility, With<Paused>>,
  ) {
    let visibility = if time.is_paused() {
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
  ) {
    commands.spawn((
      DespawnOnExit(Phase::Title),
      Self::panel(&mut images),
      children![
        (
          Label::new(game.name, Ink::Bone, 4),
          Transform::from_xyz(0.0, 10.0, 1.0),
        ),
        (
          Blink,
          Label::new(Self::PROMPT, Ink::Gold, 1),
          Transform::from_xyz(0.0, -20.0, 1.0),
        ),
      ],
    ));
  }
}
