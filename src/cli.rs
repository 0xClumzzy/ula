use crate::quote::Category;

pub const HELP: &str = "\
ula - a short quote from hackers, philosophers and psychologists

usage:
  ula                        print a random quote (fastfetch-style splash)
  ula <category>             print a random quote from one category
  ula --plain                print one bare line, for scripts and pipes
  ula --list                 list every quote
  ula --add \"text\" --author \"who\" -c <category>
  ula --hook                 print the shell hook for your rc file

categories:
  hacker, philosopher, psychologist, artist, writer, scripture

options:
  -c, --category <CAT>        restrict to one category
  -l, --list                  list quotes instead of printing one
  -a, --add <TEXT>            add a quote to your personal collection
      --author <NAME>         author of the quote being added
      --hook                  print the snippet for ~/.zshrc or ~/.bashrc
      --plain                 no card, no color, one line
      --no-color              disable colors
  -h, --help                  show this help
  -V, --version               show the version
";

#[derive(Default)]
pub struct Args {
    pub category: Option<Category>,
    pub list: bool,
    pub add: Option<String>,
    pub author: Option<String>,
    pub hook: bool,
    pub plain: bool,
    pub no_color: bool,
}

pub enum Parsed {
    Run(Args),
    Help,
    Version,
}

impl Args {
    pub fn parse() -> Parsed {
        let mut args = Args::default();
        let mut it = std::env::args().skip(1);
        while let Some(arg) = it.next() {
            match arg.as_str() {
                "-h" | "--help" => return Parsed::Help,
                "-V" | "--version" => return Parsed::Version,
                "-l" | "--list" => args.list = true,
                "--hook" => args.hook = true,
                "--plain" => args.plain = true,
                "--no-color" => args.no_color = true,
                "-c" | "--category" => {
                    let value = it.next().unwrap_or_else(|| crate::die("--category needs a value"));
                    args.category = Some(category(&value));
                }
                "-a" | "--add" => {
                    let value = it.next().unwrap_or_else(|| crate::die("--add needs a quote"));
                    args.add = Some(value);
                }
                "--author" => {
                    let value = it.next().unwrap_or_else(|| crate::die("--author needs a name"));
                    args.author = Some(value);
                }
                other if other.starts_with('-') => {
                    crate::die(&format!("unknown option: {other} (try --help)"));
                }
                other => args.category = Some(category(other)),
            }
        }
        Parsed::Run(args)
    }
}

fn category(value: &str) -> Category {
    Category::parse(value).unwrap_or_else(|| {
        crate::die(&format!(
            "unknown category: {value} (hacker, philosopher, psychologist, artist, writer, scripture)"
        ))
    })
}
