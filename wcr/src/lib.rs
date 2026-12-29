#[derive(Debug)]
pub struct Config {
    files: Vec<String>,
    lines: bool,
    words: bool,
    bytes: bool,
    chars: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            files: vec!["-".to_string()],
            lines: false,
            words: false,
            bytes: false,
            chars: false,
        }
    }
}

pub fn get_args() -> Config {
    Config::default()
}

pub fn run(config: &Config) {
    println!("{:?}", config);
}
