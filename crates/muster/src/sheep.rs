use super::*;

#[derive(Clone, Component, Copy, Debug, PartialEq)]
#[require(Depth, Transient)]
pub(crate) struct Sheep {
  pub(crate) kind: Kind,
  pub(crate) mood: Mood,
  pub(crate) range: f32,
  pub(crate) spell: f32,
  pub(crate) velocity: Vec2,
  pub(crate) whim: Vec2,
}

impl Sheep {
  const AMBLE: f32 = 30.0;

  const CALM: f32 = 1.5;

  const DRIFT: f32 = 9.0;

  const FEAR: f32 = 46.0;

  const FLEE: f32 = 130.0;

  const FUNNEL: f32 = 50.0;

  const GAP: f32 = 13.0;

  const GRIP: f32 = 400.0;

  const HERD: f32 = 64.0;

  const HUDDLE: f32 = 16.0;

  const LURE: f32 = 35.0;

  const MARGIN: f32 = 14.0;

  const PUSH: f32 = 70.0;

  const RADIUS: f32 = 5.0;

  const ROAM: f32 = 10.0;

  const SHY: f32 = 45.0;

  const SPARKS: u8 = 6;

  const SULK: f32 = 2.5;

  const TETHER: f32 = 18.0;

  const TROT: f32 = 60.0;

  pub(crate) fn bundle(
    kind: Kind,
    spot: Vec2,
    spell: f32,
    skin: &Skin,
  ) -> impl Bundle {
    let frames = skin.frames(kind, Mood::Grazing);

    (
      Self::new(kind, spell),
      Sprite::from_image(frames[0].clone()),
      Gait {
        frames,
        ..default()
      },
      Transform::from_translation(spot.extend(3.0)),
    )
  }

  pub(crate) fn dress(
    skin: Res<Skin>,
    mut commands: Commands,
    mut sheep: Query<(Entity, &Sheep, &mut Gait, Option<&Spot>)>,
  ) {
    for (entity, sheep, mut gait, spot) in &mut sheep {
      let frames = skin.frames(sheep.kind, sheep.mood);

      if gait.frames != frames {
        gait.frames = frames;
      }

      let name = sheep.spot();

      if spot.map(|spot| spot.0) == name {
        continue;
      }

      if let Some(name) = name {
        commands.entity(entity).insert(Spot(name));
      } else {
        commands.entity(entity).remove::<Spot>();
      }
    }
  }

  fn muse(&mut self, delta: f32, number: u8, rng: &mut Rng) {
    self.spell -= delta;

    if self.spell > 0.0 {
      return;
    }

    let sulk = self.mood == Mood::Grazing
      && self.kind == Kind::Ewe
      && rng.roll() < Round::sulkiness(number);

    *self = if sulk {
      Self {
        mood: Mood::Sulking,
        spell: Self::SULK,
        whim: Vec2::ZERO,
        ..*self
      }
    } else {
      let whim = if rng.roll() < 0.5 {
        Vec2::ZERO
      } else {
        Vec2::from_angle(TAU * rng.roll()) * Self::ROAM
      };

      Self {
        mood: Mood::Grazing,
        spell: 1.0 + 2.0 * rng.roll(),
        whim,
        ..*self
      }
    };
  }

  pub(crate) fn new(kind: Kind, spell: f32) -> Self {
    Self {
      kind,
      mood: Mood::Grazing,
      range: 0.0,
      spell,
      velocity: Vec2::ZERO,
      whim: Vec2::ZERO,
    }
  }

  pub(crate) fn pen(
    mut commands: Commands,
    mut round: ResMut<Round>,
    mut sheep: Query<(&mut Sheep, &Transform)>,
  ) {
    for (mut sheep, transform) in &mut sheep {
      let position = transform.translation.xy();

      if !sheep.mood.herdable() || !Pen::holds(position) {
        continue;
      }

      sheep.mood = Mood::Penned(round.penned);
      round.penned = round.penned.saturating_add(1);
      round.score = round.score.saturating_add(Round::POINTS);

      Burst::spawn(&mut commands, position, Ink::Gold, Self::SPARKS);
      commands.spawn(Sound::Coin);
    }
  }

  pub(crate) fn spot(self) -> Option<&'static str> {
    match (self.kind, self.mood) {
      (Kind::Ewe, Mood::Sulking) => Some("sulker"),
      (Kind::Goat, Mood::Grazing) => Some("goat"),
      _ => None,
    }
  }

  pub(crate) fn startle(&mut self, shove: Vec2) {
    self.mood = Mood::Grazing;
    self.spell = Self::CALM;
    self.velocity += shove;
  }

  pub(crate) fn steer(
    dog: Single<&Transform, (With<Dog>, Without<Sheep>)>,
    round: Res<Round>,
    time: Res<Time>,
    mut rng: ResMut<Rng>,
    mut sheep: Query<(Entity, &mut Sheep, &mut Transform, &mut Gait)>,
  ) {
    let delta = time.delta_secs();

    let dog = dog.translation.xy();

    let flock = sheep
      .iter()
      .filter(|(_, sheep, ..)| sheep.mood.herdable())
      .map(|(entity, _, transform, _)| (entity, transform.translation.xy()))
      .collect::<Vec<(Entity, Vec2)>>();

    for (entity, mut sheep, mut transform, mut gait) in &mut sheep {
      let position = transform.translation.xy();

      sheep.range = position.distance(dog);

      if sheep.mood.herdable() && round.number > 1 {
        sheep.muse(delta, round.number, &mut rng);
      }

      let desired = match sheep.mood {
        Mood::Carried => continue,
        Mood::Grazing => sheep.urge(entity, position, dog, &flock),
        Mood::Penned(stall) => {
          ((Pen::stall(stall) - position) * 2.0).clamp_length_max(Self::AMBLE)
        }
        Mood::Sulking => Vec2::ZERO,
      };

      sheep.velocity = sheep.velocity.move_towards(desired, Self::GRIP * delta);

      let next = Pen::confine(position + sheep.velocity * delta, Self::RADIUS);

      gait.advance(next - position);

      transform.translation = next.extend(transform.translation.z);
    }
  }

  fn urge(
    &self,
    entity: Entity,
    position: Vec2,
    dog: Vec2,
    flock: &[(Entity, Vec2)],
  ) -> Vec2 {
    let away = position - dog;

    let distance = away.length();

    let others = flock
      .iter()
      .filter(|(other, _)| *other != entity)
      .map(|(_, at)| *at - position);

    let spread = others
      .clone()
      .filter(|offset| offset.length() < Self::GAP)
      .map(|offset| {
        -offset.normalize_or(Vec2::Y)
          * Self::PUSH
          * (1.0 - offset.length() / Self::GAP)
      })
      .sum::<Vec2>();

    let shy = -position.signum()
      * (Vec2::ONE - (Meadow::EDGE - position.abs()) / Self::MARGIN)
        .max(Vec2::ZERO)
      * Self::SHY;

    if self.kind == Kind::Goat {
      let chase = if distance > Self::TETHER {
        -away / distance * Self::TROT
      } else {
        Vec2::ZERO
      };

      return chase + shy + spread + self.whim;
    }

    let scare = if distance < Self::FEAR {
      away.normalize_or(Vec2::X) * Self::FLEE * (1.0 - distance / Self::FEAR)
    } else {
      Vec2::ZERO
    };

    let gate = Pen::MOUTH - position;

    let lure = if scare != Vec2::ZERO && gate.length() < Self::FUNNEL {
      gate.normalize_or_zero() * Self::LURE
    } else {
      Vec2::ZERO
    };

    let (sum, count) = others
      .filter(|offset| offset.length() < Self::HERD)
      .fold((Vec2::ZERO, 0.0), |(sum, count), offset| {
        (sum + offset, count + 1.0)
      });

    let drift = if count > 0.0 && (sum / count).length() > Self::HUDDLE {
      (sum / count).clamp_length_max(Self::DRIFT)
    } else {
      Vec2::ZERO
    };

    scare + lure + drift + shy + spread + self.whim
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  fn sheep(kind: Kind, mood: Mood) -> Sheep {
    Sheep {
      mood,
      ..Sheep::new(kind, 9.0)
    }
  }

  #[test]
  fn bundle() {
    let mut world = World::new();

    let entity = world
      .spawn(Sheep::bundle(
        Kind::Goat,
        Vec2::new(1.0, 2.0),
        9.0,
        &Skin::default(),
      ))
      .id();

    assert_eq!(
      (
        world.get::<Sheep>(entity).unwrap(),
        world.get::<Transform>(entity).unwrap().translation,
        world.get::<Depth>(entity).is_some(),
        world.get::<Transient>(entity).is_some(),
      ),
      (
        &sheep(Kind::Goat, Mood::Grazing),
        Vec3::new(1.0, 2.0, 3.0),
        true,
        true,
      ),
    );
  }

  #[test]
  fn dress() {
    let mut world = World::new();

    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images).unwrap();

    let expected = [
      (skin.frames(Kind::Ewe, Mood::Sulking), Some("sulker")),
      (skin.frames(Kind::Goat, Mood::Grazing), Some("goat")),
      (skin.frames(Kind::Goat, Mood::Penned(0)), None),
    ];

    world.insert_resource(skin);

    let flock = [
      (Kind::Ewe, Mood::Sulking),
      (Kind::Goat, Mood::Grazing),
      (Kind::Goat, Mood::Penned(0)),
    ]
    .map(|(kind, mood)| {
      world
        .spawn((sheep(kind, mood), Gait::default(), Spot("foo")))
        .id()
    });

    world.run_system_once(Sheep::dress).unwrap();

    assert_eq!(
      flock.map(|sheep| {
        (
          world.get::<Gait>(sheep).unwrap().frames.clone(),
          world.get::<Spot>(sheep).map(|spot| spot.0),
        )
      }),
      expected,
    );
  }

  #[test]
  fn muse() {
    #[track_caller]
    fn case(
      seed: u32,
      kind: Kind,
      mood: Mood,
      spell: f32,
      expected: (Mood, f32, Vec2),
    ) {
      let mut sheep = Sheep {
        spell,
        whim: Vec2::X,
        ..sheep(kind, mood)
      };

      sheep.muse(0.5, 2, &mut Rng::new(seed));

      assert_eq!((sheep.mood, sheep.spell, sheep.whim), expected);
    }

    let sulking = (Mood::Sulking, 2.5, Vec2::ZERO);

    let idle = (Mood::Grazing, 1.031_494_1, Vec2::ZERO);

    case(
      0,
      Kind::Ewe,
      Mood::Grazing,
      1.0,
      (Mood::Grazing, 0.5, Vec2::X),
    );
    case(0, Kind::Ewe, Mood::Grazing, 0.5, sulking);
    case(0, Kind::Goat, Mood::Grazing, 0.5, idle);
    case(0, Kind::Ewe, Mood::Sulking, 0.5, idle);

    case(
      12345,
      Kind::Goat,
      Mood::Grazing,
      0.5,
      (
        Mood::Grazing,
        2.311_523_4,
        Vec2::new(-7.908_174_5, 6.120_521_5),
      ),
    );
  }

  #[test]
  fn pen() {
    #[track_caller]
    fn case(mood: Mood, x: f32, expected: (Mood, u8, u32, usize, &[Sound])) {
      let mut world = World::new();

      world.insert_resource(Round {
        penned: 2,
        score: 20,
        ..default()
      });

      let entity = world
        .spawn((sheep(Kind::Ewe, mood), Transform::from_xyz(x, 0.0, 3.0)))
        .id();

      world.run_system_once(Sheep::pen).unwrap();

      let round = world.resource::<Round>();

      let (penned, score) = (round.penned, round.score);

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          world.get::<Sheep>(entity).unwrap().mood,
          penned,
          score,
          world.query::<&Lifetime>().iter(&world).count(),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case(Mood::Grazing, 100.0, (Mood::Grazing, 2, 20, 0, &[]));

    case(
      Mood::Grazing,
      104.0,
      (Mood::Penned(2), 3, 30, 6, &[Sound::Coin]),
    );

    case(
      Mood::Sulking,
      104.0,
      (Mood::Penned(2), 3, 30, 6, &[Sound::Coin]),
    );

    case(Mood::Carried, 104.0, (Mood::Carried, 2, 20, 0, &[]));
    case(Mood::Penned(0), 104.0, (Mood::Penned(0), 2, 20, 0, &[]));
  }

  #[test]
  fn steer() {
    #[track_caller]
    fn case(kind: Kind, mood: Mood, x: f32, y: f32, expected: [f32; 4]) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(250));

      world.insert_resource(Rng::new(0));
      world.insert_resource(time);
      world.init_resource::<Round>();

      world.spawn((Dog::default(), Transform::from_xyz(0.0, 0.0, 3.0)));

      let entity = world
        .spawn((
          sheep(kind, mood),
          Gait::default(),
          Transform::from_xyz(x, y, 3.0),
        ))
        .id();

      world.spawn((
        sheep(Kind::Ewe, Mood::Grazing),
        Gait::default(),
        Transform::from_xyz(60.0, 60.0, 3.0),
      ));

      world.run_system_once(Sheep::steer).unwrap();

      let [right, up, x, y] = expected;

      assert_eq!(
        (
          world.get::<Sheep>(entity).unwrap().velocity,
          world.get::<Transform>(entity).unwrap().translation,
        ),
        (Vec2::new(right, up), Vec3::new(x, y, 3.0)),
      );
    }

    case(Kind::Ewe, Mood::Grazing, 23.0, 0.0, [65.0, 0.0, 39.25, 0.0]);
    case(Kind::Ewe, Mood::Grazing, -80.0, 0.0, [0.0, 0.0, -80.0, 0.0]);
    case(
      Kind::Ewe,
      Mood::Grazing,
      60.0,
      30.0,
      [0.0, 9.0, 60.0, 32.25],
    );
    case(
      Kind::Ewe,
      Mood::Grazing,
      60.0,
      54.0,
      [0.0, -37.692_31, 60.0, 44.576_923],
    );
    case(Kind::Ewe, Mood::Grazing, 60.0, 46.0, [0.0, 0.0, 60.0, 46.0]);
    case(
      Kind::Ewe,
      Mood::Grazing,
      -9.0,
      86.0,
      [0.0, -32.142_857, -9.0, 77.964_29],
    );
    case(Kind::Ewe, Mood::Sulking, 23.0, 0.0, [0.0, 0.0, 23.0, 0.0]);
    case(Kind::Ewe, Mood::Carried, 23.0, 0.0, [0.0, 0.0, 23.0, 0.0]);
    case(
      Kind::Ewe,
      Mood::Penned(0),
      112.0,
      0.0,
      [30.0, 0.0, 119.5, 0.0],
    );
    case(
      Kind::Goat,
      Mood::Grazing,
      -80.0,
      0.0,
      [60.0, 0.0, -65.0, 0.0],
    );
    case(
      Kind::Goat,
      Mood::Grazing,
      -18.0,
      0.0,
      [0.0, 0.0, -18.0, 0.0],
    );
  }

  #[test]
  fn whims() {
    #[track_caller]
    fn case(number: u8, expected: (Mood, f32)) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(250));

      world.insert_resource(Rng::new(0));
      world.insert_resource(Round::new(number));
      world.insert_resource(time);

      world.spawn((Dog::default(), Transform::from_xyz(0.0, 0.0, 3.0)));

      let entity = world
        .spawn((
          Sheep::new(Kind::Ewe, 0.25),
          Gait::default(),
          Transform::from_xyz(80.0, 0.0, 3.0),
        ))
        .id();

      world.run_system_once(Sheep::steer).unwrap();

      let sheep = world.get::<Sheep>(entity).unwrap();

      assert_eq!((sheep.mood, sheep.range), expected);
    }

    case(1, (Mood::Grazing, 80.0));
    case(2, (Mood::Sulking, 80.0));
  }
}
