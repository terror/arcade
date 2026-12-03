use super::*;

#[derive(Clone, Copy, Component, Debug, PartialEq)]
#[require(Prop)]
pub(crate) struct Lantern {
  pub(crate) drift: f32,
  pub(crate) fuel: f32,
  pub(crate) kind: Kind,
}

impl Lantern {
  const FLICKER: f32 = 0.22;

  pub(crate) const FUEL: f32 = 3.0;

  pub(crate) const LIMIT: f32 = 108.0;

  pub(crate) const PATIENCE: f32 = 20.0;

  pub(crate) const REACH: f32 = 40.0;

  pub(crate) fn burn(&mut self, delta: f32) {
    if self.kind == Kind::Lamp {
      self.fuel = (self.fuel - delta).max(0.0);
    }
  }

  pub(crate) fn drift(
    time: Res<Time>,
    mut lanterns: Query<(&mut Lantern, &mut Transform)>,
  ) {
    for (mut lantern, mut transform) in &mut lanterns {
      if lantern.drift == 0.0 {
        continue;
      }

      let x = transform.translation.x + lantern.drift * time.delta_secs();

      if x.abs() > Self::LIMIT {
        lantern.drift = -lantern.drift.abs() * x.signum();
      }

      transform.translation.x = x.clamp(-Self::LIMIT, Self::LIMIT);
    }
  }

  pub(crate) fn glow(
    skin: Res<Skin>,
    mut lanterns: Query<(&Lantern, &mut Sprite), Changed<Lantern>>,
  ) {
    for (lantern, mut sprite) in &mut lanterns {
      let frame = &skin.lamp[lantern.level()];

      if lantern.kind == Kind::Lamp && sprite.image != *frame {
        sprite.image = frame.clone();
      }
    }
  }

  pub(crate) fn level(self) -> usize {
    if self.fuel <= 0.0 {
      0
    } else if self.fuel <= 1.0 {
      1
    } else if self.fuel <= 2.0 {
      2
    } else {
      3
    }
  }

  pub(crate) fn lit(self) -> bool {
    self.kind == Kind::Zapper || self.fuel > 0.0
  }

  pub(crate) fn spawn(
    self,
    commands: &mut Commands,
    skin: &Skin,
    at: Vec2,
  ) -> Entity {
    let mut lantern = commands.spawn((
      self,
      Sprite::from_image(skin.lamp[self.level()].clone()),
      Transform::from_translation(at.extend(1.0)),
    ));

    if self.kind == Kind::Zapper {
      lantern.insert(Animation::new(skin.zapper.to_vec(), Self::FLICKER));
    }

    lantern.id()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn lantern(drift: f32, fuel: f32, kind: Kind) -> Lantern {
    Lantern { drift, fuel, kind }
  }

  #[test]
  fn burn() {
    #[track_caller]
    fn case(fuel: f32, kind: Kind, expected: (f32, usize, bool)) {
      let mut lantern = lantern(0.0, fuel, kind);

      lantern.burn(0.5);

      assert_eq!((lantern.fuel, lantern.level(), lantern.lit()), expected);
    }

    case(3.0, Kind::Lamp, (2.5, 3, true));
    case(2.5, Kind::Lamp, (2.0, 2, true));
    case(1.5, Kind::Lamp, (1.0, 1, true));
    case(0.25, Kind::Lamp, (0.0, 0, false));
    case(0.0, Kind::Zapper, (0.0, 0, true));
  }

  #[test]
  fn drift() {
    #[track_caller]
    fn case(drift: f32, x: f32, expected: (f32, f32)) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(500));

      world.insert_resource(time);

      let entity = world
        .spawn((
          lantern(drift, 3.0, Kind::Lamp),
          Transform::from_xyz(x, 0.0, 0.0),
        ))
        .id();

      world.run_system_once(Lantern::drift).unwrap();

      assert_eq!(
        (
          world.get::<Lantern>(entity).unwrap().drift,
          world.get::<Transform>(entity).unwrap().translation.x,
        ),
        expected,
      );
    }

    case(0.0, 10.0, (0.0, 10.0));
    case(20.0, 10.0, (20.0, 20.0));
    case(20.0, 105.0, (-20.0, 108.0));
    case(-20.0, -105.0, (20.0, -108.0));
  }

  #[test]
  fn glow() {
    let mut world = World::new();

    let mut images = Assets::<Image>::default();

    let skin = Skin::new(&mut images).unwrap();

    let expected = [skin.lamp[1].clone(), Handle::default()];

    world.insert_resource(skin);

    let lanterns = [Kind::Lamp, Kind::Zapper].map(|kind| {
      world
        .spawn((lantern(0.0, 0.5, kind), Sprite::default()))
        .id()
    });

    world.run_system_once(Lantern::glow).unwrap();

    assert_eq!(
      lanterns.map(|entity| world.get::<Sprite>(entity).unwrap().image.clone()),
      expected,
    );
  }

  #[test]
  fn spawn() {
    #[track_caller]
    fn case(kind: Kind, expected: bool) {
      let mut world = World::new();

      let entity = lantern(0.0, 3.0, kind).spawn(
        &mut world.commands(),
        &Skin::default(),
        Vec2::new(1.0, 2.0),
      );

      world.flush();

      assert_eq!(
        (
          world.get::<Transform>(entity).unwrap().translation,
          world.get::<Animation>(entity).is_some(),
          world.get::<Prop>(entity).is_some(),
        ),
        (Vec3::new(1.0, 2.0, 1.0), expected, true),
      );
    }

    case(Kind::Lamp, false);
    case(Kind::Zapper, true);
  }
}
