use {clap::Parser, std::process};

#[derive(Parser)]
struct Arguments {
  #[arg(default_value = "rally")]
  game: String,
}

fn main() {
  if let Err(error) = arcade::run(&Arguments::parse().game) {
    eprintln!("error: {error}");
    process::exit(1);
  }
}
