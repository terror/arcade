use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
#[require(Transient)]
pub(crate) struct Guest {
  pub(crate) goal: u8,
  pub(crate) kind: Kind,
  pub(crate) mood: f32,
  pub(crate) place: Place,
  pub(crate) ticket: u32,
}

impl Guest {
  const CHEER: u8 = 6;

  const DESPAIR: u8 = 5;

  pub(crate) const ENTRY: f32 = -150.0;

  const HUFF: f32 = 140.0;

  const JOLT: f32 = 3.0;

  const LAYER: f32 = 3.0;

  const LINGER: f32 = 0.7;

  const QUEUE: f32 = -36.0;

  pub(crate) const REACH: f32 = -120.0;

  const RELIEF: f32 = 5.0;

  const RISE: f32 = 24.0;

  const SEAT: f32 = 12.0;

  const SPACING: f32 = 20.0;

  const WIGGLE: f32 = 0.4;

  pub(crate) fn alight(
    self,
    commands: &mut Commands,
    entity: Entity,
    from: Vec3,
  ) -> u32 {
    let tip = self.tip();

    let room = Hotel::ROOMS[usize::from(self.ticket % 2 == 1)];

    if self.happy() {
      Burst::spawn(commands, from.xy(), Ink::Gold, Self::CHEER);
    }

    Self::dismiss(
      commands,
      entity,
      from,
      room.into(),
      self.kind.pace(),
      Label::new(format!("+{tip}"), Ink::Gold, 1),
    );

    tip
  }

  pub(crate) fn board(&mut self, seat: u8) {
    self.mood = self.mood.max(Self::RELIEF);
    self.place = Place::Car(seat);
  }

  fn dismiss(
    commands: &mut Commands,
    entity: Entity,
    from: Vec3,
    exit: f32,
    speed: f32,
    note: Label,
  ) {
    commands
      .entity(entity)
      .despawn_children()
      .remove::<(Guest, Spot)>()
      .insert((
        Glide {
          speed,
          target: Vec2::new(exit, from.y),
        },
        Lifetime::new((exit - from.x).abs() / speed),
      ));

    commands.spawn((
      note,
      Body {
        velocity: Vec2::new(0.0, Self::RISE),
        ..default()
      },
      Lifetime::new(Self::LINGER),
      Transient,
      Transform::from_xyz(from.x, from.y + 14.0, Self::LAYER + 3.0),
    ));
  }

  pub(crate) fn fret(
    time: Res<Time>,
    mut commands: Commands,
    mut guests: Query<(Entity, &mut Guest, &mut Sprite, &Transform)>,
    mut shake: ResMut<Shake>,
    mut tally: ResMut<Tally>,
  ) {
    for (entity, mut guest, mut sprite, transform) in &mut guests {
      guest.mood = (guest.mood - time.delta_secs()).max(0.0);

      if guest.mood > 0.0 {
        continue;
      }

      let from = transform.translation;

      let exit = if guest.place.riding() {
        from.x
      } else {
        Self::ENTRY
      };

      sprite.flip_x = true;
      tally.stormed = tally.stormed.saturating_add(1);
      shake.jolt(Self::JOLT);

      Burst::spawn(&mut commands, from.xy(), Ink::Cherry, Self::DESPAIR);

      Self::dismiss(
        &mut commands,
        entity,
        from,
        exit,
        Self::HUFF,
        Label::new("!", Ink::Cherry, 2),
      );

      commands.spawn(Sound::Hurt);
    }
  }

  pub(crate) fn happy(self) -> bool {
    self.mood >= self.kind.patience() / 2.0
  }

  pub(crate) fn point(
    guests: Query<(Entity, &Guest, Option<&Spot>)>,
    mut commands: Commands,
  ) {
    for (entity, guest, spot) in &guests {
      let name = guest.spot();

      if spot.is_none_or(|spot| spot.0 != name) {
        commands.entity(entity).insert(Spot(name));
      }
    }
  }

  pub(crate) fn seat(seat: u8) -> f32 {
    Self::SEAT * (1.0 - f32::from(seat))
  }

  fn slot(ahead: usize) -> f32 {
    Self::QUEUE
      - Self::SPACING * f32::from(u8::try_from(ahead).unwrap_or(u8::MAX))
  }

  pub(crate) fn spawn(self, commands: &mut Commands, skin: &Skin, feet: f32) {
    let frames = skin.frames(self.kind);

    let rise = self.kind.size().y / 2.0;

    commands.spawn((
      self,
      Sprite::from_image(frames.first().cloned().unwrap_or_default()),
      Animation::new(frames, Self::WIGGLE),
      Transform::from_xyz(Self::ENTRY, feet + rise, Self::LAYER),
      children![
        (
          Label::new(self.goal.to_string(), Ink::Gold, 1),
          Transform::from_xyz(0.5, rise + 4.5, 0.1),
        ),
        (
          Meter,
          Sprite::from_color(Ink::Lime, Meter::SIZE),
          Transform::from_xyz(0.0, -rise - 1.0, 0.1),
        ),
      ],
    ));
  }

  pub(crate) fn spot(self) -> &'static str {
    if self.place.riding() {
      "rider"
    } else if self.happy() {
      "guest"
    } else {
      "fretting"
    }
  }

  pub(crate) fn tip(self) -> u32 {
    if self.happy() {
      self.kind.tip() * 2
    } else {
      self.kind.tip()
    }
  }

  pub(crate) fn walk(
    lift: Res<Lift>,
    time: Res<Time>,
    mut guests: Query<(&Guest, &mut Transform)>,
  ) {
    let queue = guests
      .iter()
      .map(|(guest, _)| (guest.place, guest.ticket))
      .collect::<Vec<(Place, u32)>>();

    for (guest, mut transform) in &mut guests {
      let (x, feet) = match guest.place {
        Place::Car(seat) => (Self::seat(seat), lift.feet()),
        Place::Landing(floor) => {
          let ahead = queue
            .iter()
            .filter(|(place, ticket)| {
              *place == guest.place && *ticket < guest.ticket
            })
            .count();

          (Self::slot(ahead), Hotel::feet(floor).into())
        }
      };

      let step = guest.kind.pace() * time.delta_secs();

      transform.translation.x +=
        (x - transform.translation.x).clamp(-step, step);

      transform.translation.y = feet + guest.kind.size().y / 2.0;
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn guest(kind: Kind, mood: f32, place: Place, ticket: u32) -> Guest {
    Guest {
      goal: 1,
      kind,
      mood,
      place,
      ticket,
    }
  }

  fn world() -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(100));

    world.insert_resource(time);
    world.init_resource::<Lift>();
    world.init_resource::<Shake>();
    world.init_resource::<Tally>();

    world
  }

  #[test]
  fn alight() {
    #[track_caller]
    fn case(mood: f32, ticket: u32, expected: (u32, Vec2, f32, usize)) {
      let mut world = World::new();

      let guest = guest(Kind::Imp, mood, Place::Car(0), ticket);

      let entity = world.spawn(guest).id();

      let tip =
        guest.alight(&mut world.commands(), entity, Vec3::new(-2.0, 9.0, 3.0));

      world.flush();

      assert_eq!(
        (
          tip,
          world.get::<Glide>(entity).unwrap().target,
          world
            .query_filtered::<&Transform, With<Label>>()
            .single(&world)
            .unwrap()
            .translation
            .y,
          world.query::<&Lifetime>().iter(&world).count(),
        ),
        expected,
      );
    }

    case(12.0, 0, (20, Vec2::new(58.0, 9.0), 23.0, 8));
    case(11.0, 1, (10, Vec2::new(98.0, 9.0), 23.0, 2));
  }

  #[test]
  fn board() {
    #[track_caller]
    fn case(mood: f32, expected: f32) {
      let mut boarded = guest(Kind::Imp, mood, Place::Landing(2), 0);

      boarded.board(1);

      assert_eq!(boarded, guest(Kind::Imp, expected, Place::Car(1), 0));
    }

    case(9.0, 9.0);
    case(1.0, 5.0);
  }

  #[test]
  fn fret() {
    #[track_caller]
    fn case(
      mood: f32,
      place: Place,
      expected: (Option<f32>, bool, u8, Option<f32>, usize, &[Sound]),
    ) {
      let mut world = world();

      let entity = world
        .spawn((
          guest(Kind::Imp, mood, place, 0),
          Spot("foo"),
          Sprite::default(),
          Transform::from_xyz(-36.0, 9.0, 3.0),
          children![Meter],
        ))
        .id();

      world.run_system_once(Guest::fret).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          world.get::<Guest>(entity).map(|guest| guest.mood),
          world.get::<Spot>(entity).is_some(),
          world.resource::<Tally>().stormed,
          world.get::<Glide>(entity).map(|glide| glide.target.x),
          world.query::<&Meter>().iter(&world).count(),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case(1.0, Place::Landing(2), (Some(0.9), true, 0, None, 1, &[]));

    case(
      0.05,
      Place::Landing(2),
      (None, false, 1, Some(-150.0), 0, &[Sound::Hurt]),
    );

    case(
      0.05,
      Place::Car(0),
      (None, false, 1, Some(-36.0), 0, &[Sound::Hurt]),
    );
  }

  #[test]
  fn point() {
    #[track_caller]
    fn case(mood: f32, place: Place, expected: &str) {
      let mut world = World::new();

      let entity = world
        .spawn((guest(Kind::Imp, mood, place, 0), Spot("foo")))
        .id();

      world.run_system_once(Guest::point).unwrap();

      assert_eq!(world.get::<Spot>(entity).unwrap().0, expected);
    }

    case(12.0, Place::Landing(2), "guest");
    case(11.0, Place::Landing(2), "fretting");
    case(11.0, Place::Car(0), "rider");
  }

  #[test]
  fn spawn() {
    let mut world = World::new();

    let guest = guest(Kind::Giant, 5.0, Place::Landing(2), 7);

    guest.spawn(&mut world.commands(), &Skin::default(), -61.0);

    world.flush();

    let (spawned, translation, children) = world
      .query::<(&Guest, &Transform, &Children)>()
      .single(&world)
      .map(|(guest, transform, children)| {
        (*guest, transform.translation, children.to_vec())
      })
      .unwrap();

    let text = world.query::<&Label>().single(&world).unwrap().text.clone();

    assert_eq!(
      (
        spawned,
        translation,
        children
          .into_iter()
          .map(|child| world.get::<Transform>(child).unwrap().translation)
          .collect::<Vec<Vec3>>(),
        text.as_str(),
      ),
      (
        guest,
        Vec3::new(-150.0, -53.0, 3.0),
        vec![Vec3::new(0.5, 12.5, 0.1), Vec3::new(0.0, -9.0, 0.1)],
        "1",
      ),
    );
  }

  #[test]
  fn tip() {
    #[track_caller]
    fn case(kind: Kind, mood: f32, expected: u32) {
      assert_eq!(guest(kind, mood, Place::Car(0), 0).tip(), expected);
    }

    case(Kind::Imp, 12.0, 20);
    case(Kind::Imp, 11.0, 10);
    case(Kind::Giant, 20.0, 60);
  }

  #[test]
  fn walk() {
    let mut world = world();

    world.resource_mut::<Lift>().height = 40.0;

    let guests = [
      (Kind::Imp, Place::Landing(2), 3, -150.0),
      (Kind::Giant, Place::Landing(2), 5, -60.0),
      (Kind::Imp, Place::Landing(3), 4, -30.0),
      (Kind::Slime, Place::Car(0), 1, 0.0),
      (Kind::Imp, Place::Car(2), 2, -12.0),
    ]
    .map(|(kind, place, ticket, x)| {
      world
        .spawn((
          guest(kind, 5.0, place, ticket),
          Transform::from_xyz(x, 0.0, 3.0),
        ))
        .id()
    });

    world.run_system_once(Guest::walk).unwrap();

    assert_eq!(
      guests.map(|guest| world.get::<Transform>(guest).unwrap().translation),
      [
        Vec3::new(-138.0, -55.0, 3.0),
        Vec3::new(-56.0, -53.0, 3.0),
        Vec3::new(-36.0, -23.0, 3.0),
        Vec3::new(4.8, -47.0, 3.0),
        Vec3::new(-12.0, -47.0, 3.0),
      ],
    );
  }
}
