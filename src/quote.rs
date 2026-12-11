use std::fs;
use std::io::Write;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    Hacker,
    Philosopher,
    Psychologist,
    Artist,
    Writer,
    Scripture,
}

impl Category {
    pub const ALL: [Category; 6] = [
        Category::Hacker,
        Category::Philosopher,
        Category::Psychologist,
        Category::Artist,
        Category::Writer,
        Category::Scripture,
    ];

    pub fn parse(value: &str) -> Option<Category> {
        match value.trim().to_ascii_lowercase().as_str() {
            "hacker" | "hackers" | "code" => Some(Category::Hacker),
            "philosopher" | "philosophers" | "philosophy" => Some(Category::Philosopher),
            "psychologist" | "psychologists" | "psychology" | "psych" => {
                Some(Category::Psychologist)
            }
            "artist" | "artists" | "rapper" | "rappers" | "rap" | "hiphop" | "hip-hop"
            | "music" | "musician" => Some(Category::Artist),
            "writer" | "writers" | "poet" | "poets" | "poetry" | "author" | "authors"
            | "novelist" | "novelists" | "story" | "stories" | "storyteller" => {
                Some(Category::Writer)
            }
            "scripture" | "scriptures" | "bible" | "biblical" | "verse" | "verses" | "gospel"
            | "holy" => Some(Category::Scripture),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Category::Hacker => "hacker",
            Category::Philosopher => "philosopher",
            Category::Psychologist => "psychologist",
            Category::Artist => "artist",
            Category::Writer => "writer",
            Category::Scripture => "scripture",
        }
    }
}

pub struct Quote {
    pub category: Category,
    pub author: String,
    pub text: String,
}

/// Every known quote: the ones baked into the binary plus the personal ones.
pub fn all() -> Vec<Quote> {
    let mut quotes = parse(include_str!("../quotes.txt"));
    if let Some(path) = user_file() {
        if let Ok(data) = fs::read_to_string(path) {
            quotes.extend(parse(&data));
        }
    }
    quotes
}

fn parse(data: &str) -> Vec<Quote> {
    data.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let mut parts = line.splitn(3, '|');
            let category = Category::parse(parts.next()?)?;
            let author = parts.next()?.trim();
            let text = parts.next()?.trim();
            if author.is_empty() || text.is_empty() {
                return None;
            }
            Some(Quote {
                category,
                author: author.to_string(),
                text: text.to_string(),
            })
        })
        .collect()
}

/// Where personal quotes live: $XDG_DATA_HOME/ula/quotes.txt
pub fn user_file() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
        })?;
    Some(base.join("ula").join("quotes.txt"))
}

pub fn add(text: &str, author: &str, category: Category) -> std::io::Result<PathBuf> {
    let path = user_file().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "neither XDG_DATA_HOME nor HOME is set",
        )
    })?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let text = text.replace(|c: char| c == '\n' || c == '\r' || c == '\t', " ");
    let author = author.replace(
        |c: char| c == '\n' || c == '\r' || c == '\t' || c == '|',
        " ",
    );
    let mut file = fs::OpenOptions::new().create(true).append(true).open(&path)?;
    writeln!(file, "{}|{}|{}", category.name(), author.trim(), text.trim())?;
    Ok(path)
}

pub fn pick<'a>(quotes: &'a [Quote], seed: u64) -> Option<&'a Quote> {
    if quotes.is_empty() {
        return None;
    }
    let mut rng = Rng::new(seed);
    Some(&quotes[rng.below(quotes.len())])
}

/// Tiny xorshift so a quote costs no dependencies.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_embedded_quotes() {
        let quotes = parse(include_str!("../quotes.txt"));
        assert!(quotes.len() > 50);
        assert!(quotes
            .iter()
            .all(|q| !q.text.is_empty() && !q.author.is_empty()));
        for category in Category::ALL {
            assert!(quotes.iter().any(|q| q.category == category));
        }
    }

    #[test]
    fn skips_comments_and_bad_lines() {
        let data = "# comment\n\nhacker|Someone|Hello\nnope|X|Y\nhacker|A|\nbad\n";
        let quotes = parse(data);
        assert_eq!(quotes.len(), 1);
        assert_eq!(quotes[0].text, "Hello");
    }

    #[test]
    fn picks_something_from_the_set() {
        let quotes = parse("hacker|A|One\nhacker|B|Two\n");
        for seed in 1..100 {
            let picked = pick(&quotes, seed).unwrap();
            assert!(picked.text == "One" || picked.text == "Two");
        }
        assert!(pick(&[], 42).is_none());
    }

    #[test]
    fn category_aliases() {
        assert_eq!(Category::parse("hackers"), Some(Category::Hacker));
        assert_eq!(Category::parse("philosophy"), Some(Category::Philosopher));
        assert_eq!(Category::parse("psych"), Some(Category::Psychologist));
        assert_eq!(Category::parse("rapper"), Some(Category::Artist));
        assert_eq!(Category::parse("poet"), Some(Category::Writer));
        assert_eq!(Category::parse("poetry"), Some(Category::Writer));
        assert_eq!(Category::parse("bible"), Some(Category::Scripture));
        assert_eq!(Category::parse("math"), None);
    }
}
