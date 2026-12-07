use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "echor")]
#[command(author = "Alexy V.<alexaat@yahoo.co.uk>")]
#[command(
    version,
    about = "Custom echo command",
    long_about = None,
    help_template = "NAME: {name}\nVERSION: {version}\nAUTHOR: {author}\nABOUT: {about}\n\n{usage}\n\n{all-args}"
)]

struct Cli {
    #[arg(required = true)]
    text: Vec<String>,

    ///Do not print newline
    #[arg(short, default_value_t = false)]
    n: bool,
}

fn main() {
    let cli = Cli::parse();
    print!("{}{}", cli.text.join(" "), if cli.n { "" } else { "\n" });
}
