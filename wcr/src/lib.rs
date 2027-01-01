use clap::{ArgGroup, Parser};
use regex::bytes;
use std::error::Error;
use std::fs;
use std::io::{BufReader, Read};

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
    bytes: Option<usize>,
    lines: Option<usize>,
    chars: Option<usize>,
    words: Option<usize>,
}

impl Default for FileInfo {
    fn default() -> Self {
        Self {
            file: None,
            bytes: None,
            lines: None,
            chars: None,
            words: None,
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
    let mut infos = build_raw_infos(&config.files);
    filter_infos(&mut infos, &config);
    add_total_info(&mut infos);
    println!("{:#?}", infos); //print_report(&file_infos, &config);
}

fn build_raw_infos(files: &Vec<String>) -> Vec<Result<FileInfo, String>> {
    let mut file_infos: Vec<Result<FileInfo, String>> = vec![];
    for path in files {
        let reader = read(&path);
        match reader {
            Ok(mut reader) => {
                let mut buff = String::new();
                if let Err(e) = reader.read_to_string(&mut buff) {
                    file_infos.push(Err(format!("{}", e)));
                    continue;
                }
                let file_path: Option<String> = if path == "-" {
                    None
                } else {
                    Some(String::from(path))
                };
                let mut file_info = count(buff);
                file_info.file = file_path;
                file_infos.push(Ok(file_info));
            }
            Err(e) => file_infos.push(Err(format!("{}", e))),
        }
    }
    file_infos
}
fn filter_infos(infos: &mut Vec<Result<FileInfo, String>>, config: &Config) {
    for info in infos {
        if let Ok(info) = info {
            if !config.bytes {
                info.bytes = None;
            }
            if !config.chars {
                info.chars = None;
            }
            if !config.lines {
                info.lines = None;
            }
            if !config.words {
                info.words = None;
            }
        }
    }
}
fn add_total_info(infos: &mut Vec<Result<FileInfo, String>>) {
    let mut total_info = FileInfo::default();
    total_info.file = Some("total".to_string());
    let mut counter: usize = 0;
    for info in &mut *infos {
        if let Ok(info) = info {
            counter += 1;
            if let Some(bytes) = info.bytes {
                match total_info.bytes {
                    Some(b) => total_info.bytes = Some(b + bytes),
                    None => total_info.bytes = Some(bytes),
                }
            }
            if let Some(chars) = info.chars {
                match total_info.chars {
                    Some(c) => total_info.chars = Some(c + chars),
                    None => total_info.chars = Some(chars),
                }
            }
            if let Some(words) = info.words {
                match total_info.words {
                    Some(w) => total_info.words = Some(w + words),
                    None => total_info.words = Some(words),
                }
            }
            if let Some(lines) = info.lines {
                match total_info.lines {
                    Some(l) => total_info.lines = Some(l + lines),
                    None => total_info.lines = Some(lines),
                }
            }
        }
    }
    if counter > 1 {
        infos.push(Ok(total_info));
    }
}
// fn print_report(file_infos: &Vec<Result<FileInfo, String>>, config: &Config) {
//     for info in file_infos {
//         println!(
//             "{:>8}{:>8}{:>8}{:>8} {:?}",
//             info.lines, info.words, info.chars, info.bytes, info.file
//         );
//     }
// }

pub fn count(input: String) -> FileInfo {
    let bytes = Some(input.bytes().len());
    let lines = Some(input.matches("\n").count());
    let chars = Some(input.chars().count());
    let words = Some(input.split_whitespace().count());
    FileInfo {
        file: None,
        bytes,
        lines,
        chars,
        words,
    }
}

fn read(path: &str) -> Result<Box<dyn Read>, Box<dyn Error>> {
    if path == "-" {
        Ok(Box::new(BufReader::new(std::io::stdin())))
    } else {
        let file = fs::File::open(path)?;
        Ok(Box::new(BufReader::new(file)))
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
            bytes: Some(216),
            lines: Some(9),
            chars: Some(183),
            words: Some(30),
        };
        assert_eq!(file_info, expected);
    }
}
