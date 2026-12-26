use clap::Parser;
use regex::Regex;
use std::{
    error::Error,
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

pub fn run() {
    let config = ConfigArgs::parse();
    let mut make_offset = false;
    match validate_arguments(&config) {
        Ok(config) => {
            for f in &config.file {
                match get_reader(f.as_str()) {
                    Ok(reader) => match config.counts {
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
                                let byte = byte.unwrap();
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
                            bytes.read_to_end(&mut buffer).unwrap();
                            let s = String::from_utf8_lossy(&buffer);
                            print!("{}", s);
                            make_offset = true;
                        }
                    },
                    Err(e) => {
                        let mut message = format!("headr: cannot open '{}' for reading: {}", f, e);
                        if let Ok(re) = Regex::new(r" \(os error \d+\)") {
                            message = re.replace_all(message.as_str(), "").into();
                        }
                        eprintln!("{}", message);
                    }
                }
            }
        }
        Err(e) => eprintln!("{}", e),
    }
}

fn get_reader(file: &str) -> Result<Box<dyn Read>, Box<dyn Error>> {
    if file == "-" {
        Ok(Box::new(BufReader::new(std::io::stdin())))
    } else {
        let file = fs::File::open(file)?;
        Ok(Box::new(BufReader::new(file)))
    }
}

fn validate_arguments(config_args: &ConfigArgs) -> Result<Config, String> {
    let mut config = Config {
        file: vec!["-".into()],
        counts: COUNTS::LINES(10),
    };

    if let Some(file) = &config_args.file {
        config.file = file.clone();
    }

    match &config_args.lines {
        Some(lines) => match &config_args.bytes {
            Some(_) => {
                return Err(format!("headr: can't combine line and byte counts"));
            }
            None => match lines.parse::<usize>() {
                Ok(lines) => {
                    if lines < 1 {
                        return Err(format!("headr: illegal line count -- {}", lines));
                    }
                    config.counts = COUNTS::LINES(lines);
                }
                Err(_) => {
                    return Err(format!("headr: illegal line count -- {}", lines));
                }
            },
        },
        None => match &config_args.bytes {
            Some(bytes) => match bytes.parse::<usize>() {
                Ok(bytes) => {
                    if bytes < 1 {
                        return Err(format!("headr: illegal byte count -- {}", bytes));
                    }
                    config.counts = COUNTS::BYTES(bytes);
                }
                Err(_) => {
                    return Err(format!("headr: illegal byte count -- {}", bytes));
                }
            },
            None => {}
        },
    }
    Ok(config)
}
