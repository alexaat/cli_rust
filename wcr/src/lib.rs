use clap::{ArgGroup, Parser};
//use regex::bytes;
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
    let column_width = calculate_column_width(&infos);
    filter_infos(&mut infos, &config);
    add_total_info(&mut infos);
    print_infos(&infos, column_width);
}

fn build_raw_infos(files: &Vec<String>) -> Vec<Result<FileInfo, String>> {
    let mut file_infos: Vec<Result<FileInfo, String>> = vec![];
    for path in files {
        let reader = read(&path);
        match reader {
            Ok(mut reader) => {
                let mut buff = String::new();
                if let Err(e) = reader.read_to_string(&mut buff) {
                    file_infos.push(Err(format!("{}: {}", path, e)));
                    continue;
                }
                let file_path: Option<String> = if path == "-" {
                    Some(String::new())
                } else {
                    Some(String::from(path))
                };
                let mut file_info = count(buff);
                file_info.file = file_path;
                file_infos.push(Ok(file_info));
            }
            Err(e) => file_infos.push(Err(format!("{}: {}", path, e))),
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
    for info in &mut *infos {
        if let Ok(info) = info {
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
    if infos.len() > 1 {
        infos.push(Ok(total_info));
    }
}

fn calculate_column_width(infos: &Vec<Result<FileInfo, String>>) -> usize {
    let mut num = 1;
    for info in infos {
        if let Ok(info) = info {
            let values = [info.bytes, info.chars, info.words, info.lines];
            for value in values {
                let n = value.unwrap_or(1).to_string().len();
                if n > num {
                    num = n;
                }
            }
        }
    }
    num
}

fn print_infos(infos: &Vec<Result<FileInfo, String>>, width: usize) {
    let mut arg_counter: usize = 0;
    for info in infos {
        match info {
            Ok(info) => {
                let mut pattern = String::from("");
                let mut first_entry = true;
                for value in [info.lines, info.words, info.chars, info.bytes] {
                    if let Some(value) = value {
                        arg_counter += 1;
                        if first_entry {
                            pattern = format!("{:>width$}", value);
                            first_entry = false;
                        } else {
                            pattern = format!("{} {:>width$}", pattern, value);
                        }
                    }
                }
                if let Some(file) = &info.file {
                    if !file.is_empty() {
                        pattern = format!("{} {}", pattern, file);
                    }
                }

                if arg_counter == 1 && infos.len() == 1 {
                    pattern = pattern.trim_start().to_string();
                }
                println!("{}", pattern);
            }
            Err(e) => eprintln!("{}", e),
        }
    }
}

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
