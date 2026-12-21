use clap::{ArgGroup, Parser};

#[derive(Parser, Debug)]
#[command(version, about = "Print the first 10 lines of each FILE to standard output.", long_about = None)]
// #[command(group(
//     ArgGroup::new("mode")
//         .args(["lines", "bytes"])
//         .multiple(false)
//         /*"headr: can't combine line and byte counts"*/
//         /*the argument '--lines <LINES>' cannot be used with '--bytes <BYTES>'*/
// ))]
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
    match validate_arguments(&config) {
        Ok(config) => {
            println!("{:?}", config);
        }
        Err(e) => eprintln!("{}", e),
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
