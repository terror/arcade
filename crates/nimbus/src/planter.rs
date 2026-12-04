use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Planter {
  pub(crate) alive: bool,
  pub(crate) growth: f32,
  pub(crate) kind: Kind,
  pub(crate) moisture: f32,
  pub(crate) thirst: f32,
}

impl Planter {
  const BLOOM: f32 = 15.0;

  pub(crate) const FULL: f32 = 100.0;

  pub(crate) const MOIST: f32 = 30.0;

  const STAGES: [f32; 4] = [3.0, 6.0, 9.0, 12.0];

  const WILT: f32 = 6.0;

  pub(crate) fn cactus() -> Self {
    Self {
      kind: Kind::Cactus,
      moisture: 0.0,
      ..default()
    }
  }

  pub(crate) fn parched(self) -> bool {
    self.kind == Kind::Flower && self.moisture <= 0.0
  }

  pub(crate) fn soak(&mut self) {
    if self.alive {
      self.moisture = (self.moisture + self.kind.soak()).min(Self::FULL);
    }
  }

  pub(crate) fn spot(self) -> Option<&'static str> {
    self.alive.then_some(match self.kind {
      Kind::Cactus => "cactus",
      Kind::Flower => "pot",
    })
  }

  pub(crate) fn stage(self) -> usize {
    Self::STAGES
      .into_iter()
      .filter(|stage| self.growth >= *stage)
      .count()
  }

  pub(crate) fn tick(&mut self, drying: f32, delta: f32) -> Option<Fate> {
    if !self.alive {
      return None;
    }

    let drowned = self.kind == Kind::Cactus && self.moisture >= Self::FULL;

    self.moisture = (self.moisture - drying * delta).max(0.0);

    self.thirst = if self.parched() {
      self.thirst + delta
    } else {
      0.0
    };

    if drowned || self.thirst >= Self::WILT {
      self.alive = false;
      return Some(Fate::Died);
    }

    if self.kind == Kind::Flower && self.moisture >= Self::MOIST {
      self.growth += delta;
    }

    if self.growth >= Self::BLOOM {
      self.growth = 0.0;
      return Some(Fate::Bloomed);
    }

    None
  }
}

impl Default for Planter {
  fn default() -> Self {
    Self {
      alive: true,
      growth: 0.0,
      kind: Kind::Flower,
      moisture: Self::FULL / 2.0,
      thirst: 0.0,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn soak() {
    #[track_caller]
    fn case(mut planter: Planter, expected: f32) {
      planter.soak();
      assert_eq!(planter.moisture, expected);
    }

    case(Planter::default(), 54.0);
    case(Planter::cactus(), 6.0);

    case(
      Planter {
        moisture: 99.0,
        ..default()
      },
      100.0,
    );

    case(
      Planter {
        alive: false,
        ..default()
      },
      50.0,
    );
  }

  #[test]
  fn spot() {
    #[track_caller]
    fn case(planter: Planter, expected: Option<&str>) {
      assert_eq!(planter.spot(), expected);
    }

    case(Planter::default(), Some("pot"));
    case(Planter::cactus(), Some("cactus"));

    case(
      Planter {
        alive: false,
        ..default()
      },
      None,
    );
  }

  #[test]
  fn stage() {
    #[track_caller]
    fn case(growth: f32, expected: usize) {
      assert_eq!(
        Planter {
          growth,
          ..default()
        }
        .stage(),
        expected
      );
    }

    case(0.0, 0);
    case(3.0, 1);
    case(8.0, 2);
    case(14.0, 4);
  }

  #[test]
  fn tick() {
    #[track_caller]
    fn case(mut planter: Planter, expected: (Option<Fate>, Planter)) {
      assert_eq!((planter.tick(4.0, 0.5), planter), expected);
    }

    case(
      Planter::default(),
      (
        None,
        Planter {
          growth: 0.5,
          moisture: 48.0,
          ..default()
        },
      ),
    );

    case(
      Planter {
        moisture: 1.0,
        ..default()
      },
      (
        None,
        Planter {
          moisture: 0.0,
          thirst: 0.5,
          ..default()
        },
      ),
    );

    case(
      Planter {
        moisture: 0.0,
        thirst: 5.5,
        ..default()
      },
      (
        Some(Fate::Died),
        Planter {
          alive: false,
          moisture: 0.0,
          thirst: 6.0,
          ..default()
        },
      ),
    );

    case(
      Planter {
        growth: 14.5,
        ..default()
      },
      (
        Some(Fate::Bloomed),
        Planter {
          moisture: 48.0,
          ..default()
        },
      ),
    );

    case(
      Planter {
        moisture: 2.0,
        ..Planter::cactus()
      },
      (None, Planter::cactus()),
    );

    case(
      Planter {
        moisture: 100.0,
        ..Planter::cactus()
      },
      (
        Some(Fate::Died),
        Planter {
          alive: false,
          moisture: 98.0,
          ..Planter::cactus()
        },
      ),
    );

    case(
      Planter {
        alive: false,
        ..default()
      },
      (
        None,
        Planter {
          alive: false,
          ..default()
        },
      ),
    );
  }
}
