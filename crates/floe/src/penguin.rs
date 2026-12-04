use super::*;

#[derive(Component, Debug, PartialEq)]
pub(crate) struct Penguin {
  pub(crate) cell: I16Vec2,
  pub(crate) combo: u32,
  pub(crate) dash: Timer,
  pub(crate) heading: Vec2,
  pub(crate) press: f32,
  pub(crate) sink: Option<Timer>,
}

impl Penguin {
  const ACCELERATION: f32 = 120.0;

  const AIM: f32 = 5.0;

  const BURST: f32 = 160.0;

  const CLEAR: f32 = 88.0;

  const DRAG: f32 = 0.3;

  const GAIN: f32 = 2.0;

  const GRIP: f32 = 4.0;

  const JOLT: f32 = 4.0;

  const LAYER: f32 = 4.0;

  const LIMIT: f32 = 80.0;

  const NEAR: f32 = 48.0;

  const QUICK: f32 = 0.3;

  const RANGE: f32 = 56.0;

  const REST: f32 = 0.9;

  const SINK: f32 = 0.6;

  const SLIDE: f32 = 0.4;

  const STROLL: f32 = 4.0;

  const WADDLE: f32 = 6.0;

  pub(crate) fn bundle(skin: &Skin) -> impl Bundle {
    (
      Self::default(),
      Body::default(),
      Sprite::from_image(skin.penguin[0].clone()),
      Self::home(),
    )
  }

  pub(crate) fn dash(
    controls: Res<Controls>,
    penguin: Single<(&mut Body, &mut Penguin)>,
    time: Res<Time<Virtual>>,
    mut commands: Commands,
  ) {
    let (mut body, mut penguin) = penguin.into_inner();

    let press = penguin.press;

    penguin.press = if controls.pointer.is_some() {
      press + time.delta_secs()
    } else {
      0.0
    };

    if !controls.tap
      || time.is_paused()
      || controls.pointer.is_none() && press >= Self::QUICK
      || penguin.sink.is_some()
      || !penguin.dash.is_finished()
    {
      return;
    }

    penguin.combo = 0;
    penguin.dash.reset();
    body.velocity = penguin.heading * Self::BURST;

    commands.spawn(Sound::Jump);
  }

  pub(crate) fn drown(
    penguin: Single<&mut Penguin>,
    time: Res<Time>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
  ) {
    let mut penguin = penguin.into_inner();

    if penguin
      .sink
      .as_mut()
      .is_some_and(|sink| sink.tick(time.delta()).just_finished())
    {
      outcome.0 = "GAME OVER".into();
      next.set(Phase::Over);
    }
  }

  fn home() -> Transform {
    Transform::from_translation(
      Sea::GRID.center(Sea::START).as_vec2().extend(Self::LAYER),
    )
  }

  pub(crate) fn pose(
    penguin: Single<(&Body, &Penguin, &mut Sprite, &mut Transform)>,
    skin: Res<Skin>,
    time: Res<Time>,
  ) {
    let (body, penguin, mut sprite, mut transform) = penguin.into_inner();

    let sliding = penguin.sliding();

    let frame = if sliding {
      &skin.slide
    } else if body.velocity.length() > Self::STROLL
      && (time.elapsed_secs() * Self::WADDLE).rem_euclid(2.0) >= 1.0
    {
      &skin.penguin[1]
    } else {
      &skin.penguin[0]
    };

    if sprite.image != *frame {
      sprite.image = frame.clone();
    }

    transform.rotation = if sliding {
      Quat::from_rotation_z(
        (penguin.heading.to_angle() / FRAC_PI_2).round() * FRAC_PI_2,
      )
    } else {
      Quat::IDENTITY
    };
  }

  pub(crate) fn reset(
    penguin: Single<(&mut Body, &mut Penguin, &mut Transform, &mut Visibility)>,
  ) {
    let (mut body, mut penguin, mut transform, mut visibility) =
      penguin.into_inner();

    *body = Body::default();
    *penguin = Self::default();
    *transform = Self::home();
    *visibility = Visibility::Inherited;
  }

  pub(crate) fn scout(
    beacon: Single<(Entity, Option<&Spot>, &Transform), With<Beacon>>,
    fish: Query<&Transform, With<Fish>>,
    ice: Res<Ice>,
    penguin: Single<(&Body, &Penguin, &Transform)>,
    mut commands: Commands,
    mut status: ResMut<Status>,
  ) {
    let (entity, spot, anchor) = *beacon;

    let (body, penguin, transform) = *penguin;

    let position = transform.translation.xy();

    let speed = body.velocity.length();

    let moving = penguin.sink.is_none() && speed > Self::STROLL;

    let water = if moving {
      ice.water(
        position,
        body.velocity / speed,
        (speed / Self::DRAG).min(Self::NEAR),
      )
    } else {
      None
    };

    let peril = (penguin.sink.is_some() || water.is_some()).to_string();

    if status.get("peril") != Some(peril.as_str()) {
      status.set("peril", peril);
    }

    let target = if let Some(point) = water.filter(|_| !penguin.sliding()) {
      Some(("water", point))
    } else if moving
      && penguin.dash.is_finished()
      && ice.water(position, penguin.heading, Self::CLEAR).is_none()
    {
      fish
        .iter()
        .map(|fish| fish.translation.xy())
        .find(|fish| {
          let offset = *fish - position;

          (0.0..Self::RANGE).contains(&offset.dot(penguin.heading))
            && offset.perp_dot(penguin.heading).abs() < Self::AIM
        })
        .map(|fish| ("prey", fish))
    } else {
      None
    };

    match target {
      Some((name, point))
        if spot.is_none_or(|spot| spot.0 != name)
          || anchor.translation.xy() != point =>
      {
        commands
          .entity(entity)
          .insert((Spot(name), Transform::from_translation(point.extend(0.0))));
      }
      None if spot.is_some() => {
        commands.entity(entity).remove::<Spot>();
      }
      _ => {}
    }
  }

  pub(crate) fn sliding(&self) -> bool {
    self.dash.elapsed_secs() < Self::SLIDE
  }

  pub(crate) fn steer(
    controls: Res<Controls>,
    penguin: Single<(&mut Body, &mut Penguin, &Transform)>,
    time: Res<Time>,
  ) {
    let (mut body, mut penguin, transform) = penguin.into_inner();

    penguin.dash.tick(time.delta());

    if penguin.sink.is_some() {
      return;
    }

    let sliding = penguin.sliding();

    let limit = if sliding { Self::BURST } else { Self::LIMIT };

    let velocity = body.velocity.clamp_length_max(limit);

    if velocity.length() > Self::STROLL {
      penguin.heading = velocity.normalize();
    }

    let acceleration = if sliding {
      Vec2::ZERO
    } else if let Some(pointer) = controls.pointer {
      let cruise = ((pointer - transform.translation.xy()) * Self::GAIN)
        .clamp_length_max(Self::LIMIT);

      ((cruise - velocity) * Self::GRIP).clamp_length_max(Self::ACCELERATION)
    } else {
      controls.axis.normalize_or_zero() * Self::ACCELERATION
    };

    *body = Body {
      acceleration,
      drag: if sliding { 0.0 } else { Self::DRAG },
      velocity,
    };
  }

  pub(crate) fn track(
    penguin: Single<(&mut Body, &mut Penguin, &Transform, &mut Visibility)>,
    mut commands: Commands,
    mut ice: ResMut<Ice>,
    mut shake: ResMut<Shake>,
  ) {
    let (mut body, mut penguin, transform, mut visibility) =
      penguin.into_inner();

    if penguin.sink.is_some() {
      return;
    }

    let position = transform.translation.xy();

    let cell = Sea::GRID.cell(position);

    if cell != Some(penguin.cell) {
      if ice.tiles.get(&penguin.cell) == Some(&Tile::Cracked) {
        commands.spawn(Sound::Pop);
      }

      ice.leave(penguin.cell);
    }

    if let Some(cell) = cell.filter(|cell| ice.tiles.contains_key(cell)) {
      penguin.cell = cell;
      return;
    }

    *body = Body::default();
    penguin.sink = Some(Timer::from_seconds(Self::SINK, TimerMode::Once));
    *visibility = Visibility::Hidden;
    shake.jolt(Self::JOLT);
    commands.spawn(Sound::Hurt);
    Burst::spawn(&mut commands, position, Ink::Aqua, 12);
  }
}

impl Default for Penguin {
  fn default() -> Self {
    let mut dash = Timer::from_seconds(Self::REST, TimerMode::Once);
    dash.finish();

    Self {
      cell: Sea::START,
      combo: 0,
      dash,
      heading: Vec2::X,
      press: 0.0,
      sink: None,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn sliding() -> Penguin {
    let mut penguin = Penguin {
      heading: Vec2::Y,
      ..default()
    };

    penguin.dash.reset();
    penguin
  }

  fn sunk(seconds: f32) -> Penguin {
    Penguin {
      sink: Some(Timer::from_seconds(seconds, TimerMode::Once)),
      ..default()
    }
  }

  fn world(
    controls: Controls,
    penguin: Penguin,
    position: Vec2,
    velocity: Vec2,
  ) -> (World, Entity) {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(100));

    world.insert_resource(controls);
    world.insert_resource(time);
    world.init_resource::<Ice>();
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Shake>();
    world.init_resource::<Time<Virtual>>();

    let penguin = world
      .spawn((
        penguin,
        Body {
          velocity,
          ..default()
        },
        Sprite::default(),
        Transform::from_translation(position.extend(4.0)),
        Visibility::Inherited,
      ))
      .id();

    (world, penguin)
  }

  #[test]
  fn dash() {
    #[track_caller]
    fn case(
      controls: Controls,
      penguin: Penguin,
      paused: bool,
      expected: (Vec2, bool, f32, &[Sound]),
    ) {
      let (mut world, penguin) =
        world(controls, penguin, Vec2::ZERO, Vec2::ZERO);

      if paused {
        world.resource_mut::<Time<Virtual>>().pause();
      }

      world.run_system_once(Penguin::dash).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let (body, penguin) = (
        world.get::<Body>(penguin).unwrap(),
        world.get::<Penguin>(penguin).unwrap(),
      );

      assert_eq!(
        (
          body.velocity,
          penguin.sliding(),
          penguin.press,
          sounds.as_slice(),
        ),
        expected,
      );
    }

    let tap = || Controls {
      tap: true,
      ..default()
    };

    let pressed = |press| Penguin { press, ..default() };

    let idle = (Vec2::ZERO, false, 0.0, <&[Sound]>::default());

    case(Controls::default(), Penguin::default(), false, idle);
    case(tap(), Penguin::default(), true, idle);
    case(tap(), pressed(0.5), false, idle);
    case(tap(), sunk(1.0), false, idle);
    case(tap(), sliding(), false, (Vec2::ZERO, true, 0.0, &[]));
    case(
      tap(),
      pressed(0.1),
      false,
      (Vec2::new(160.0, 0.0), true, 0.0, &[Sound::Jump]),
    );

    case(
      Controls {
        pointer: Some(Vec2::ZERO),
        ..tap()
      },
      pressed(0.5),
      false,
      (Vec2::new(160.0, 0.0), true, 0.5, &[Sound::Jump]),
    );
  }

  #[test]
  fn drown() {
    #[track_caller]
    fn case(penguin: Penguin, expected: (&str, bool)) {
      let (mut world, _) =
        world(Controls::default(), penguin, Vec2::ZERO, Vec2::ZERO);

      world.run_system_once(Penguin::drown).unwrap();

      assert_eq!(
        (
          world.resource::<Outcome>().0.as_str(),
          matches!(
            world.resource::<NextState<Phase>>(),
            NextState::Pending(Phase::Over),
          ),
        ),
        expected,
      );
    }

    case(Penguin::default(), ("", false));
    case(sunk(0.5), ("", false));
    case(sunk(0.05), ("GAME OVER", true));
  }

  #[test]
  fn pose() {
    #[track_caller]
    fn case(penguin: Penguin, speed: f32, expected: (usize, Quat)) {
      let (mut world, penguin) = world(
        Controls::default(),
        penguin,
        Vec2::ZERO,
        Vec2::new(speed, 0.0),
      );

      let skin = Skin::new(&mut Assets::<Image>::default()).unwrap();

      let frames = [
        skin.penguin[0].clone(),
        skin.penguin[1].clone(),
        skin.slide.clone(),
      ];

      world.insert_resource(skin);

      world
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(100));

      world.run_system_once(Penguin::pose).unwrap();

      let image = &world.get::<Sprite>(penguin).unwrap().image;

      assert_eq!(
        (
          frames.iter().position(|frame| frame == image).unwrap(),
          world.get::<Transform>(penguin).unwrap().rotation,
        ),
        expected,
      );
    }

    case(Penguin::default(), 0.0, (0, Quat::IDENTITY));
    case(Penguin::default(), 50.0, (1, Quat::IDENTITY));
    case(sliding(), 50.0, (2, Quat::from_rotation_z(FRAC_PI_2)));
  }

  #[test]
  fn reset() {
    let (mut world, penguin) = world(
      Controls::default(),
      sunk(1.0),
      Vec2::new(50.0, 9.0),
      Vec2::new(3.0, 4.0),
    );

    world.entity_mut(penguin).insert(Visibility::Hidden);

    world.run_system_once(Penguin::reset).unwrap();

    assert_eq!(
      (
        world.get::<Body>(penguin).unwrap(),
        world.get::<Penguin>(penguin).unwrap(),
        world.get::<Transform>(penguin).unwrap(),
        world.get::<Visibility>(penguin).unwrap(),
      ),
      (
        &Body::default(),
        &Penguin::default(),
        &Transform::from_xyz(0.0, 0.0, 4.0),
        &Visibility::Inherited,
      ),
    );
  }

  #[test]
  fn scout() {
    #[track_caller]
    fn case(
      penguin: Penguin,
      x: f32,
      speed: f32,
      expected: (Option<&str>, Vec3, Option<&str>),
    ) {
      let (mut world, _) = world(
        Controls::default(),
        penguin,
        Vec2::new(x, 0.0),
        Vec2::new(speed, 0.0),
      );

      world.init_resource::<Status>();

      world.spawn((Fish(I16Vec2::ZERO), Transform::from_xyz(48.0, 0.0, 3.0)));

      let beacon = world
        .spawn((Beacon, Spot("foo"), Transform::default()))
        .id();

      world.run_system_once(Penguin::scout).unwrap();

      assert_eq!(
        (
          world.get::<Spot>(beacon).map(|spot| spot.0),
          world.get::<Transform>(beacon).unwrap().translation,
          world.resource::<Status>().get("peril"),
        ),
        expected,
      );
    }

    case(
      Penguin::default(),
      0.0,
      0.0,
      (None, Vec3::ZERO, Some("false")),
    );
    case(sunk(1.0), 0.0, 80.0, (None, Vec3::ZERO, Some("true")));
    case(sliding(), 0.0, 80.0, (None, Vec3::ZERO, Some("false")));
    case(
      Penguin::default(),
      0.0,
      80.0,
      (Some("prey"), Vec3::new(48.0, 0.0, 0.0), Some("false")),
    );
    case(
      Penguin::default(),
      80.0,
      80.0,
      (Some("water"), Vec3::new(128.0, 0.0, 0.0), Some("true")),
    );
    case(sliding(), 80.0, 80.0, (None, Vec3::ZERO, Some("true")));
  }

  #[test]
  fn steer() {
    #[track_caller]
    fn case(
      controls: Controls,
      penguin: Penguin,
      velocity: Vec2,
      expected: (Body, Vec2),
    ) {
      let (mut world, penguin) = world(controls, penguin, Vec2::ZERO, velocity);

      world.run_system_once(Penguin::steer).unwrap();

      assert_eq!(
        (
          *world.get::<Body>(penguin).unwrap(),
          world.get::<Penguin>(penguin).unwrap().heading,
        ),
        expected,
      );
    }

    let axis = |x, y| Controls {
      axis: Vec2::new(x, y),
      ..default()
    };

    let pointer = |x| Controls {
      pointer: Some(Vec2::new(x, 0.0)),
      ..default()
    };

    let body = |acceleration, drag, velocity| Body {
      acceleration,
      drag,
      velocity,
    };

    case(
      axis(1.0, 0.0),
      Penguin::default(),
      Vec2::ZERO,
      (body(Vec2::X * 120.0, 0.3, Vec2::ZERO), Vec2::X),
    );

    case(
      axis(0.0, -1.0),
      Penguin::default(),
      Vec2::Y * -200.0,
      (body(Vec2::Y * -120.0, 0.3, Vec2::Y * -80.0), Vec2::NEG_Y),
    );

    case(
      pointer(10.0),
      Penguin::default(),
      Vec2::ZERO,
      (body(Vec2::X * 80.0, 0.3, Vec2::ZERO), Vec2::X),
    );

    case(
      pointer(100.0),
      Penguin::default(),
      Vec2::X * 80.0,
      (body(Vec2::ZERO, 0.3, Vec2::X * 80.0), Vec2::X),
    );

    case(
      axis(1.0, 0.0),
      sliding(),
      Vec2::Y * 200.0,
      (body(Vec2::ZERO, 0.0, Vec2::Y * 160.0), Vec2::Y),
    );

    case(
      axis(1.0, 0.0),
      sunk(1.0),
      Vec2::ZERO,
      (Body::default(), Vec2::X),
    );
  }

  #[test]
  fn track() {
    #[track_caller]
    fn case(
      x: f32,
      hole: Option<I16Vec2>,
      expected: ((i16, i16), usize, bool, Visibility, Vec2, usize, &[Sound]),
    ) {
      let (mut world, penguin) = world(
        Controls::default(),
        Penguin::default(),
        Vec2::new(x, 0.0),
        Vec2::X,
      );

      if let Some(hole) = hole {
        world.resource_mut::<Ice>().tiles.remove(&hole);
      }

      world.run_system_once(Penguin::track).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let state = world.get::<Penguin>(penguin).unwrap();

      assert_eq!(
        (
          (state.cell.x, state.cell.y),
          world.resource::<Ice>().count(Tile::Cracked),
          state.sink.is_some(),
          *world.get::<Visibility>(penguin).unwrap(),
          world.get::<Body>(penguin).unwrap().velocity,
          world.query::<&Lifetime>().iter(&world).count(),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    let visible = Visibility::Inherited;

    let hidden = Visibility::Hidden;

    case(5.0, None, ((10, 6), 0, false, visible, Vec2::X, 0, &[]));
    case(7.0, None, ((11, 6), 1, false, visible, Vec2::X, 0, &[]));

    case(
      7.0,
      Some(I16Vec2::new(11, 6)),
      ((10, 6), 1, true, hidden, Vec2::ZERO, 12, &[Sound::Hurt]),
    );

    case(
      5.0,
      Some(Sea::START),
      ((10, 6), 0, true, hidden, Vec2::ZERO, 12, &[Sound::Hurt]),
    );
    case(
      200.0,
      None,
      ((10, 6), 1, true, hidden, Vec2::ZERO, 12, &[Sound::Hurt]),
    );
  }

  #[test]
  fn track_breaks_cracked_ice() {
    let (mut world, _) = world(
      Controls::default(),
      Penguin::default(),
      Vec2::new(7.0, 0.0),
      Vec2::X,
    );

    world.resource_mut::<Ice>().leave(Sea::START);

    world.run_system_once(Penguin::track).unwrap();

    assert_eq!(
      (
        world.resource::<Ice>().holes(),
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
      ),
      (1, vec![Sound::Pop]),
    );
  }
}
