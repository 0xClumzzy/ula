mod cli;
mod quote;
mod render;
mod ui;

use std::process;

use cli::{Args, Parsed};

fn main() {
    restore_sigpipe();

    let args = match Args::parse() {
        Parsed::Help => {
            print!("{}", cli::HELP);
            return;
        }
        Parsed::Version => {
            println!("ula {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Parsed::Run(args) => args,
    };

    if args.no_color {
        ui::disable();
    }

    if args.hook {
        render::hook();
        return;
    }

    if let Some(text) = &args.add {
        add_quote(text, &args);
        return;
    }

    let mut quotes = quote::all();
    if let Some(category) = args.category {
        quotes.retain(|q| q.category == category);
    }

    if args.list {
        render::list(&quotes);
        return;
    }

    if let Some(q) = quote::pick(&quotes, seed()) {
        if args.plain {
            render::plain(q);
        } else {
            render::splash(q);
        }
    }
}

fn add_quote(text: &str, args: &Args) {
    let Some(category) = args.category else {
        die("--add needs a category: -c hacker | philosopher | psychologist");
    };
    let Some(author) = args.author.as_deref() else {
        die("--add needs an author: --author \"who said it\"");
    };
    let text = text.trim();
    if text.is_empty() {
        die("the quote is empty");
    }
    if quote::all()
        .iter()
        .any(|q| q.text.eq_ignore_ascii_case(text))
    {
        render::already();
        return;
    }
    match quote::add(text, author, category) {
        Ok(path) => render::added(&path, author),
        Err(err) => die(&format!("could not save the quote: {err}")),
    }
}

fn seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15);
    nanos ^ ((process::id() as u64) << 32) ^ 0x2545_F491_4F6C_DD1D
}

pub fn die(message: &str) -> ! {
    render::error(message);
    process::exit(2);
}

/// Rust ignores SIGPIPE, which turns `ula --list | head` into a panic.
/// Restore the default disposition so pipes end quietly, like other CLIs.
#[cfg(unix)]
fn restore_sigpipe() {
    extern "C" {
        fn signal(signum: i32, handler: usize) -> usize;
    }
    const SIGPIPE: i32 = 13;
    const SIG_DFL: usize = 0;
    unsafe {
        signal(SIGPIPE, SIG_DFL);
    }
}

#[cfg(not(unix))]
fn restore_sigpipe() {}
