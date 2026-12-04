use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Tower {
  pub(crate) dishes: Vec<Kind>,
  pub(crate) lean: f32,
  pub(crate) saves: u32,
  pub(crate) spill: Option<Timer>,
  pub(crate) spin: f32,
}

impl Tower {
  const ARM: f32 = 110.0;

  const BASE: usize = 3;

  const BONUS: u32 = 100;

  const CARRY: f32 = 0.0008;

  const FLINCH: f32 = 0.03;

  const FLING: f32 = 30.0;

  pub(crate) const FULL: u8 = 16;

  const GRAVITY: f32 = 80.0;

  const JOLT: f32 = 6.0;

  const LEAN: f32 = 3.0;

  const SPILL: f32 = 1.2;

  const TIP: f32 = 0.05;

  pub(crate) fn catch(&mut self, kind: Kind, gap: f32, drift: f32) -> u32 {
    self.spin += kind.heft() * (Self::TIP * gap + Self::CARRY * drift);

    self.dishes.push(kind);

    let stack = u32::try_from(self.dishes.len()).unwrap_or(u32::MAX);

    if self.dishes.len() < usize::from(Self::FULL) {
      stack
    } else {
      self.dishes.truncate(Self::BASE);
      stack + Self::BONUS
    }
  }

  pub(crate) fn direction(&self) -> Vec2 {
    Vec2::new(self.lean.sin(), self.lean.cos())
  }

  pub(crate) fn draw(
    skin: Res<Skin>,
    tower: Res<Tower>,
    waiter: Single<&Transform, With<Waiter>>,
    mut tiers: Query<
      (&Tier, &mut Sprite, &mut Transform, &mut Visibility),
      Without<Waiter>,
    >,
  ) {
    let pivot = Waiter::pivot(&waiter);

    let layout = tower.tiers().collect::<Vec<(Kind, f32)>>();

    for (tier, mut sprite, mut transform, mut visibility) in &mut tiers {
      let Some((kind, center)) = layout.get(usize::from(tier.0)) else {
        visibility.set_if_neq(Visibility::Hidden);
        continue;
      };

      sprite.image = skin.dish(*kind);

      *transform = Transform::from_translation(
        (pivot + tower.direction() * center)
          .extend(3.0 + f32::from(tier.0) / 100.0),
      )
      .with_rotation(Quat::from_rotation_z(-tower.lean));

      visibility.set_if_neq(Visibility::Inherited);
    }
  }

  pub(crate) fn flinch(&mut self, kind: Kind, gap: f32) {
    self.spin -= kind.heft() * Self::FLINCH * gap.signum();
  }

  pub(crate) fn height(&self) -> f32 {
    self.dishes.iter().map(|kind| kind.height()).sum()
  }

  pub(crate) fn judge(
    time: Res<Time>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
    mut tower: ResMut<Tower>,
  ) {
    let spilled = tower
      .spill
      .as_mut()
      .is_some_and(|spill| spill.tick(time.delta()).just_finished());

    if spilled {
      outcome.0 = "GAME OVER".into();
      next.set(Phase::Over);
    }
  }

  pub(crate) fn sway(
    kitchen: Res<Kitchen>,
    time: Res<Time>,
    waiter: Single<&Waiter>,
    mut tower: ResMut<Tower>,
  ) {
    if tower.spill.is_some() {
      return;
    }

    let delta = time.delta_secs();

    let pull = Self::GRAVITY * kitchen.strain() * tower.lean.sin() * delta;

    let push = waiter.shove * tower.lean.cos();

    let falling = tower.lean * tower.spin > 0.0;

    tower.spin += (pull - push) / (Self::ARM + tower.height());
    tower.lean += tower.spin * delta;

    if falling && tower.lean * tower.spin <= 0.0 {
      tower.saves += 1;
    }
  }

  pub(crate) fn tiers(&self) -> impl Iterator<Item = (Kind, f32)> {
    self.dishes.iter().scan(0.0, |base, kind| {
      let center = *base + kind.height() / 2.0;
      *base += kind.height();
      Some((*kind, center))
    })
  }

  pub(crate) fn top(&self, pivot: Vec2) -> Vec2 {
    pivot + self.direction() * self.height()
  }

  pub(crate) fn topple(
    skin: Res<Skin>,
    waiter: Single<&Transform, With<Waiter>>,
    mut commands: Commands,
    mut shake: ResMut<Shake>,
    mut tower: ResMut<Tower>,
  ) {
    if tower.spill.is_some() || tower.lean.abs() <= FRAC_PI_3 {
      return;
    }

    let pivot = Waiter::pivot(&waiter);

    let direction = tower.direction();

    for (kind, center) in tower.tiers() {
      commands.spawn(Dish::bundle(
        kind,
        &skin,
        pivot + direction * center,
        direction * Self::FLING - direction.perp() * tower.spin * center,
      ));
    }

    Burst::spawn(&mut commands, tower.top(pivot), Ink::Bone, 12);

    shake.jolt(Self::JOLT);

    commands.spawn(Sound::Slide);

    tower.dishes.clear();
    tower.spill = Some(Timer::from_seconds(Self::SPILL, TimerMode::Once));
  }
}

impl Default for Tower {
  fn default() -> Self {
    Self {
      dishes: vec![Kind::Plate; Self::BASE],
      lean: Self::LEAN.to_radians(),
      saves: 0,
      spill: None,
      spin: 0.0,
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    bevy::ecs::system::RunSystemOnce,
    std::{f32::consts::FRAC_PI_2, time::Duration},
  };

  fn world(tower: Tower) -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(500));

    world.insert_resource(time);
    world.insert_resource(tower);
    world.init_resource::<Kitchen>();
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Shake>();
    world.init_resource::<Skin>();

    world.spawn((
      Waiter {
        shove: 16.0,
        speed: 0.0,
      },
      Transform::from_xyz(10.0, Waiter::Y, 2.0),
    ));

    world
  }

  #[test]
  fn catch() {
    #[track_caller]
    fn case(stack: usize, kind: Kind, expected: (u32, usize, f32)) {
      let mut tower = Tower {
        dishes: vec![Kind::Plate; stack],
        ..default()
      };

      let points = tower.catch(kind, 0.5, -50.0);

      assert_eq!((points, tower.dishes.len(), tower.spin), expected);
    }

    case(3, Kind::Plate, (4, 4, -0.014_999_999));
    case(14, Kind::Cat, (15, 15, -0.059_999_995));
    case(15, Kind::Teapot, (116, 3, -0.029_999_997));
  }

  #[test]
  fn draw() {
    let mut world = world(Tower {
      dishes: vec![Kind::Plate, Kind::Cat],
      lean: FRAC_PI_2,
      ..default()
    });

    let tiers = [0, 1, 2].map(|index| {
      world
        .spawn((Tier(index), Transform::from_xyz(1.0, 2.0, 3.0)))
        .id()
    });

    world.run_system_once(Tower::draw).unwrap();

    assert_eq!(
      tiers.map(|tier| {
        let transform = world.get::<Transform>(tier).unwrap();

        (
          transform.translation.round(),
          transform.rotation,
          *world.get::<Visibility>(tier).unwrap(),
        )
      }),
      [
        (
          Vec3::new(12.0, -55.0, 3.0),
          Quat::from_rotation_z(-FRAC_PI_2),
          Visibility::Inherited,
        ),
        (
          Vec3::new(18.0, -55.0, 3.0),
          Quat::from_rotation_z(-FRAC_PI_2),
          Visibility::Inherited,
        ),
        (Vec3::new(1.0, 2.0, 3.0), Quat::IDENTITY, Visibility::Hidden),
      ],
    );
  }

  #[test]
  fn flinch() {
    #[track_caller]
    fn case(gap: f32, expected: f32) {
      let mut tower = Tower::default();
      tower.flinch(Kind::Teapot, gap);
      assert_eq!(tower.spin, expected);
    }

    case(40.0, -0.06);
    case(-40.0, 0.06);
  }

  #[test]
  fn judge() {
    #[track_caller]
    fn case(spill: Option<f32>, expected: (&str, bool)) {
      let mut world = world(Tower {
        spill: spill
          .map(|seconds| Timer::from_seconds(seconds, TimerMode::Once)),
        ..default()
      });

      world.run_system_once(Tower::judge).unwrap();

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

    case(None, ("", false));
    case(Some(0.6), ("", false));
    case(Some(0.4), ("GAME OVER", true));
  }

  #[test]
  fn shape() {
    let tower = Tower {
      dishes: vec![Kind::Plate, Kind::Teapot, Kind::Cake],
      lean: FRAC_PI_3 / 2.0,
      ..default()
    };

    assert_eq!(
      (
        tower.height(),
        tower.tiers().collect::<Vec<(Kind, f32)>>(),
        tower.top(Vec2::new(1.0, 2.0)).round(),
      ),
      (
        20.0,
        vec![(Kind::Plate, 1.5), (Kind::Teapot, 7.0), (Kind::Cake, 15.5)],
        Vec2::new(11.0, 19.0),
      ),
    );
  }

  #[test]
  fn sway() {
    #[track_caller]
    fn case(
      lean: f32,
      spin: f32,
      spill: Option<Timer>,
      expected: (f32, f32, u32),
    ) {
      let mut world = world(Tower {
        dishes: vec![Kind::Plate; 6],
        lean,
        spill,
        spin,
        ..default()
      });

      world.run_system_once(Tower::sway).unwrap();

      let tower = world.resource::<Tower>();

      assert_eq!((tower.lean, tower.spin, tower.saves), expected);
    }

    case(0.0, 0.0, None, (-0.0625, -0.125, 0));
    case(FRAC_PI_2, 0.0, None, (1.727_046_4, 0.3125, 0));
    case(-FRAC_PI_2, 0.0, None, (-1.727_046_4, -0.3125, 0));
    case(0.5, 0.0, Some(Timer::default()), (0.5, 0.0, 0));
    case(0.1, 0.05, None, (0.078_411_214, -0.043_177_58, 1));
    case(0.5, 0.05, None, (0.545_061_35, 0.090_122_655, 0));
  }

  #[test]
  fn topple() {
    #[track_caller]
    fn case(
      lean: f32,
      spill: Option<Timer>,
      expected: (usize, usize, bool),
      cues: &[Sound],
    ) {
      let mut world = world(Tower {
        lean,
        spill,
        ..default()
      });

      world.run_system_once(Tower::topple).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      let dishes = world.query::<&Dish>().iter(&world).count();

      let tower = world.resource::<Tower>();

      assert_eq!(
        (dishes, tower.dishes.len(), tower.spill.is_some()),
        expected
      );
    }

    case(1.0, None, (0, 3, false), &[]);
    case(1.1, None, (3, 0, true), &[Sound::Slide]);
    case(-1.1, None, (3, 0, true), &[Sound::Slide]);
    case(1.1, Some(Timer::default()), (0, 3, true), &[]);
  }

  #[test]
  fn topple_flings_dishes() {
    let mut world = world(Tower {
      dishes: vec![Kind::Cat],
      lean: FRAC_PI_3 * 1.5,
      spin: 2.0,
      ..default()
    });

    world.run_system_once(Tower::topple).unwrap();

    assert_eq!(
      world
        .query::<(&Body, &Transform)>()
        .iter(&world)
        .filter(|(body, _)| body.drag == 0.0)
        .map(|(body, transform)| {
          (body.velocity.round(), transform.translation.round())
        })
        .collect::<Vec<(Vec2, Vec3)>>(),
      [(Vec2::new(30.0, -9.0), Vec3::new(15.0, -55.0, 4.0))],
    );
  }
}
