use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Order {
  Fragile,
  Swap(Direction, Direction),
  Ticking,
}

impl Order {
  pub(crate) const SWAPS: [Self; 6] = [
    Self::Swap(Direction::Left, Direction::Right),
    Self::Swap(Direction::Up, Direction::Down),
    Self::Swap(Direction::Left, Direction::Up),
    Self::Swap(Direction::Right, Direction::Down),
    Self::Swap(Direction::Left, Direction::Down),
    Self::Swap(Direction::Right, Direction::Up),
  ];

  pub(crate) fn flashes(self, direction: Direction) -> bool {
    match self {
      Self::Fragile | Self::Ticking => false,
      Self::Swap(first, second) => first == direction || second == direction,
    }
  }

  pub(crate) fn notice(self) -> String {
    match self {
      Self::Fragile => "MEMO: STAMP CRACKED BOXES".into(),
      Self::Swap(first, second) => {
        format!("MEMO: SWAP {first} + {second}").to_uppercase()
      }
      Self::Ticking => "MEMO: CLOCKS GO OPPOSITE".into(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn flashes() {
    #[track_caller]
    fn case(order: Order, expected: [bool; 4]) {
      assert_eq!(
        Direction::ALL.map(|direction| order.flashes(direction)),
        expected,
      );
    }

    case(Order::Fragile, [false; 4]);
    case(Order::Ticking, [false; 4]);

    case(
      Order::Swap(Direction::Left, Direction::Up),
      [false, true, false, true],
    );
  }

  #[test]
  fn notice() {
    #[track_caller]
    fn case(order: Order, expected: &str) {
      assert_eq!(order.notice(), expected);
    }

    case(Order::Fragile, "MEMO: STAMP CRACKED BOXES");
    case(Order::Ticking, "MEMO: CLOCKS GO OPPOSITE");

    case(
      Order::Swap(Direction::Right, Direction::Down),
      "MEMO: SWAP RIGHT + DOWN",
    );
  }
}
