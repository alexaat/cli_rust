use clap::Parser;
use std::error::Error;
use std::{
    fs,
    io::{BufReader, Read},
};

#[derive(Parser, Debug)]
#[command(version, about = "Print the first 10 lines of each FILE to standard output.", long_about = None)]
struct ConfigArgs {
    #[arg(value_name = "FILE")]
    file: Option<Vec<String>>,
    ///number all output lines (cannot be used with --bytes|-c)
    #[arg(short = 'n', long = "lines", allow_hyphen_values = true)]
    lines: Option<String>,
    ///number all output bytes (cannot be used with --lines|-n)
    #[arg(short = 'c', long = "bytes", allow_hyphen_values = true)]
    bytes: Option<String>,
}

#[derive(Debug)]
enum COUNTS {
    LINES(usize),
    BYTES(usize),
}
#[derive(Debug)]
struct Config {
    file: Vec<String>,
    counts: COUNTS,
}

#[derive(Debug)]
pub enum ERROR {
    CombineLineAndByteCount(String, String),
    IllegalLineCount(String),
    IllegalByteCount(String),
    CannotOpenForReading(String, Box<dyn Error>),
    UnknownError(Box<dyn Error>),
}

pub fn run(error_handler: fn(e: ERROR)) {
    let config = ConfigArgs::parse();
    let mut make_offset = false;

    let config = match validate_arguments(&config) {
        Ok(config) => config,
        Err(e) => {
            error_handler(e);
            return;
        }
    };

    for f in &config.file {
        let reader = match get_reader(f) {
            Ok(reader) => reader,
            Err(e) => {
                error_handler(e);
                continue;
            }
        };

        match config.counts {
            COUNTS::LINES(size) => {
                if config.file.len() > 1 {
                    if make_offset {
                        println!();
                    }
                    let header = format!("==> {} <==", f);
                    println!("{}", header);
                }

                let mut buff: Vec<u8> = vec![];
                let mut counter = 0;
                for byte in reader.bytes() {
                    let byte = match byte {
                        Ok(byte) => byte,
                        Err(e) => {
                            error_handler(ERROR::UnknownError(Box::new(e)));
                            return;
                        }
                    };

                    if byte == b'\n' {
                        let s = String::from_utf8_lossy(&buff);
                        if !s.is_empty() {
                            print!("{}\n", s);
                        }
                        buff = vec![];
                        counter += 1;
                        if counter >= size {
                            break;
                        }
                    } else {
                        buff.push(byte);
                    }
                }
                make_offset = true;
            }
            COUNTS::BYTES(size) => {
                if config.file.len() > 1 {
                    if make_offset {
                        println!();
                    }
                    let header = format!("==> {} <==", f);
                    println!("{}", header);
                }
                let mut bytes = reader.take(size as u64);
                let mut buffer: Vec<u8> = Vec::with_capacity(size);
                if let Err(e) = bytes.read_to_end(&mut buffer) {
                    error_handler(ERROR::UnknownError(Box::new(e)));
                    return;
                }
                let s = String::from_utf8_lossy(&buffer);
                print!("{}", s);
                make_offset = true;
            }
        }
    }
}

fn get_reader(file: &str) -> Result<Box<dyn Read>, ERROR> {
    if file == "-" {
        Ok(Box::new(BufReader::new(std::io::stdin())))
    } else {
        match fs::File::open(file) {
            Ok(file) => Ok(Box::new(BufReader::new(file))),
            Err(e) => {
                let err = ERROR::CannotOpenForReading(file.to_string(), Box::new(e));
                return Err(err);
            }
        }
    }
}

fn validate_arguments(config_args: &ConfigArgs) -> Result<Config, ERROR> {
    let mut config = Config {
        file: vec!["-".into()],
        counts: COUNTS::LINES(10),
    };

    if let Some(file) = &config_args.file {
        config.file = file.clone();
    }

    match &config_args.lines {
        Some(lines) => match &config_args.bytes {
            Some(bytes) => {
                return Err(ERROR::CombineLineAndByteCount(lines.clone(), bytes.clone()));
            }
            None => match lines.parse::<usize>() {
                Ok(lines) => {
                    if lines < 1 {
                        return Err(ERROR::IllegalLineCount(format!("{}", lines)));
                    }
                    config.counts = COUNTS::LINES(lines);
                }
                Err(_) => {
                    return Err(ERROR::IllegalLineCount(format!("{}", lines)));
                }
            },
        },
        None => match &config_args.bytes {
            Some(bytes) => match bytes.parse::<usize>() {
                Ok(bytes) => {
                    if bytes < 1 {
                        return Err(ERROR::IllegalByteCount(format!("{}", bytes)));
                    }
                    config.counts = COUNTS::BYTES(bytes);
                }
                Err(_) => {
                    return Err(ERROR::IllegalByteCount(format!("{}", bytes)));
                }
            },
            None => {}
        },
    }
    Ok(config)
}
