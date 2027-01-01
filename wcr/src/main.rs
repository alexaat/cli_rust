use wcr::get_args;
use wcr::run;

fn main() {
    let config = get_args();
    run(&config);
}

/*
| od -An -t u1
*/
