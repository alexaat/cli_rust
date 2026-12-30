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

#[derive(PartialEq, Debug)]
pub struct FileInfo {
    file: Option<String>,
    bytes: usize,
    lines: usize,
    chars: usize,
    words: usize,
}

impl Default for FileInfo {
    fn default() -> Self {
        Self {
            file: None,
            bytes: 0,
            lines: 0,
            chars: 0,
            words: 0,
        }
    }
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

pub fn count(input: String) -> FileInfo {
    //1. get bytes
    let bytes = input.bytes().len();
    let lines = input.matches("\n").count();
    let chars = input.chars().count();
    let words = input.split_whitespace().count();
    FileInfo {
        file: None,
        bytes,
        lines,
        chars,
        words,
    }
}

#[cfg(test)]
mod tests {
    use super::{FileInfo, count};

    #[test]
    fn text_count() {
        let text = "Hello   world!
This line	contains	tabs.
Multiple     spaces    here.

UTF-8: café naïve € £
Japanese: こんにちは 世界
Emoji: 😀 🚀 🌍
Mixed: hello	世界   café

Last line has trailing spaces      "
            .to_string();
        let file_info = count(text);
        let expected = FileInfo {
            file: None,
            bytes: 216,
            lines: 9,
            chars: 183,
            words: 30,
        };
        assert_eq!(file_info, expected);
    }
}
