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
struct Config {
    #[arg(value_name = "FILE")]
    file: Option<Vec<String>>,
    ///number all output lines (cannot be used with --bytes|-c)
    #[arg(short = 'n', long = "lines", allow_hyphen_values = true)]
    lines: Option<String>,
    ///number all output bytes (cannot be used with --lines|-n)
    #[arg(short = 'c', long = "bytes", allow_hyphen_values = true)]
    bytes: Option<String>,
}

pub fn run() {
    let mut config = Config::parse();
    if validate_arguments(&mut config) {
        println!("{:#?}", config);
    }
}

fn validate_arguments(config: &mut Config) -> bool {
    match &config.lines {
        Some(lines) => match &config.bytes {
            Some(_) => {
                eprintln!("headr: can't combine line and byte counts");
                return false;
            }
            None => match lines.parse::<usize>() {
                Ok(lines) => {
                    if lines < 1 {
                        let message = format!("headr: illegal line count -- {}", lines);
                        eprintln!("{}", message);
                        return false;
                    }
                }
                Err(_) => {
                    let message = format!("headr: illegal line count -- {}", lines);
                    eprintln!("{}", message);
                    return false;
                }
            },
        },
        None => match &config.bytes {
            Some(bytes) => match bytes.parse::<usize>() {
                Ok(bytes) => {
                    if bytes < 1 {
                        let message = format!("headr: illegal byte count -- {}", bytes);
                        eprintln!("{}", message);
                        return false;
                    }
                }
                Err(_) => {
                    let message = format!("headr: illegal byte count -- {}", bytes);
                    eprintln!("{}", message);
                    return false;
                }
            },
            None => config.lines = Some("10".to_string()),
        },
    }

    true
}
