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
    let mut config = Config::parse();
    validate_args_defaults(&mut config);
    config
}

//when no flags provided set default to lines, words and bytes
fn validate_args_defaults(config: &mut Config) {
    if [config.bytes, config.chars, config.lines, config.words]
        .iter()
        .all(|v| v == &false)
    {
        config.bytes = true;
        config.lines = true;
        config.words = true;
    }
}

pub fn run(config: &Config) {
    println!("{:?}", config);
}
