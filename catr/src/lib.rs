use clap::{ArgGroup, Parser};

#[derive(Parser, Debug)]
#[command(version, about = "Concatenate FILE(s) to standard output.", long_about = None)]
#[command(group(
    ArgGroup::new("mode")
        .args(["number", "number_nonblank"])
        .multiple(false)
))]
struct Config {
    #[arg(value_name = "FILE", default_value = "-")]
    file: Vec<String>,
    ///number all output lines (cannot be used with --number_nonblank|-b)
    #[arg(short, long)]
    number: bool,
    ///number nonempty output lines (cannot be used with --number|-n)
    #[arg(short = 'b', long)]
    number_nonblank: bool,
}

pub fn run(error_code: &mut i32) {
    let config = Config::parse();
}
