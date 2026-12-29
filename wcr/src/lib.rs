use clap::{ArgGroup, Parser};

#[derive(Parser, Debug)]
#[command(version, about = "Rust wc", long_about = None)]
#[command(group(
    ArgGroup::new("mode")
        .args(["bytes", "chars"])
        .multiple(false)
))]
pub struct Config {
    #[arg(value_name = "FILE", default_value = "-")]
    files: Vec<String>,
    ///Show byte count
    #[arg(short = 'c', long)]
    bytes: bool,
    ///Show character count   
    #[arg(short = 'm', long)]
    chars: bool,
    ///Show line count
    #[arg(short = 'l', long)]
    lines: bool,
    ///Show word count
    #[arg(short = 'w', long)]
    words: bool,
}

pub fn get_args() -> Config {
    Config::parse()
}

pub fn run(config: &Config) {
    println!("{:?}", config);
}
