use headr::{ERROR, run};
use regex::Regex;
use std::process::exit;
use std::sync::atomic::{AtomicI32, Ordering};

//disable std::process::exit with error code that makes integration tests to fail
const ENABLE_TEST: bool = false;

static ERROR_CODE: AtomicI32 = AtomicI32::new(0);

fn main() {
    run(erro_handler);
    if !ENABLE_TEST {
        exit(ERROR_CODE.load(Ordering::SeqCst));
    }
}

fn erro_handler(e: ERROR) {
    match e {
        ERROR::CombineLineAndByteCount(_, _) => {
            eprintln!("headr: can't combine line and byte counts");
            if !ENABLE_TEST {
                exit(1);
            }
        }
        ERROR::IllegalLineCount(lines) => {
            eprintln!("headr: illegal line count -- {}", lines);
            if !ENABLE_TEST {
                exit(1);
            }
        }
        ERROR::IllegalByteCount(bytes) => {
            eprintln!("headr: illegal byte count -- {}", bytes);
            if !ENABLE_TEST {
                exit(1);
            }
        }
        ERROR::CannotOpenForReading(file, e) => {
            let mut message = format!("headr: cannot open '{}' for reading: {}", file, e);
            if let Ok(re) = Regex::new(r" \(os error \d+\)") {
                message = re.replace_all(message.as_str(), "").into();
            }
            eprintln!("{}", message);
            ERROR_CODE.store(1, Ordering::SeqCst);
        }
        ERROR::UnknownError(e) => {
            eprintln!("{}", e);
            ERROR_CODE.store(1, Ordering::SeqCst);
        }
    }
}
