//! Output: the fastfetch-style startup splash, plain one-liners, lists, hooks.

use std::path::Path;

use crate::quote::{Category, Quote};
use crate::ui::{self, dim, glyph, gradient, paint, LAVENDER, MINT, PINK};

const MAX_WIDTH: usize = 58;
const MIN_WIDTH: usize = 30;
const PAD: usize = 2;

/// The startup splash: wordmark, then the quote in a little framed card.
pub fn splash(q: &Quote) {
    println!(
        "  {} {}",
        paint(glyph::HEART, PINK),
        gradient("ula", PINK, LAVENDER)
    );
    println!();
    for line in card(q) {
        println!("  {line}");
    }
    println!();
}

fn card(q: &Quote) -> Vec<String> {
    let max_width = MAX_WIDTH
        .min(terminal_width().saturating_sub(2))
        .max(MIN_WIDTH);
    let signature = format!("-- {}", q.author);
    let text_lines = wrap(&q.text, max_width - 2 - PAD * 2);
    let longest = text_lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    // snug around the text, but never narrower than the signature needs
    let width = (longest + 2 + PAD * 2)
        .max(signature.chars().count() + 2 + PAD)
        .clamp(MIN_WIDTH, max_width);

    let header_left = format!("─ {} quote ", glyph::QUOTE);
    let header_right = format!(" {} ", q.category.name());
    let fill = width.saturating_sub(2 + header_left.chars().count() + header_right.chars().count());

    let mut lines = vec![format!(
        "╭{}{}{}╮",
        paint(&header_left, PINK),
        "─".repeat(fill),
        dim(&header_right)
    )];
    lines.push(row(width, ""));
    for line in text_lines {
        lines.push(row(width, &line));
    }
    lines.push(row(width, ""));

    lines.push(right_row(width, &signature, &paint(&signature, LAVENDER)));
    lines.push(format!("╰{}╯", "─".repeat(width - 2)));
    lines
}

fn row(width: usize, text: &str) -> String {
    let padding = width.saturating_sub(PAD + 2 + text.chars().count());
    format!("│{}{text}{}│", " ".repeat(PAD), " ".repeat(padding))
}

fn right_row(width: usize, visible: &str, styled: &str) -> String {
    let padding = width.saturating_sub(PAD + 2 + visible.chars().count());
    format!("│{}{styled}{}│", " ".repeat(padding), " ".repeat(PAD))
}

/// One line, no color, no decoration: for scripts and pipes.
pub fn plain(q: &Quote) {
    println!("{} -- {}", q.text, q.author);
}

pub fn list(quotes: &[Quote]) {
    if quotes.is_empty() {
        println!("  {}", dim("no quotes"));
        return;
    }
    let mut first = true;
    for category in Category::ALL {
        let group: Vec<&Quote> = quotes.iter().filter(|q| q.category == category).collect();
        if group.is_empty() {
            continue;
        }
        if !first {
            println!();
        }
        first = false;
        println!(
            "  {} {} {}",
            paint(glyph::FLOWER, PINK),
            ui::bold(category.name()),
            dim(&format!("· {}", group.len()))
        );
        for q in group {
            println!("    {} {}", paint(glyph::QUOTE, LAVENDER), q.text);
            println!("        {}", dim(&format!("-- {}", q.author)));
        }
    }
}

pub fn hook() {
    println!(
        "  {}",
        dim("add this line to the end of your ~/.zshrc or ~/.bashrc:")
    );
    println!();
    println!(
        "    {}",
        paint("command -v ula >/dev/null && ula", LAVENDER)
    );
    println!();
    println!("  {}", dim("every new terminal opens with a quote."));
}

pub fn added(path: &Path, author: &str) {
    println!(
        "  {} {} {}",
        paint(glyph::CHECK, MINT),
        paint("saved", MINT),
        dim(&format!("-- {author}"))
    );
    println!("    {}", dim(&path.display().to_string()));
}

pub fn already() {
    println!(
        "  {} {}",
        paint(glyph::HEART, PINK),
        dim("already in the collection")
    );
}

pub fn error(message: &str) {
    eprintln!("  {} {message}", paint(glyph::CROSS, ui::RED));
}

fn terminal_width() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(80)
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let len = line.chars().count();
        let word_len = word.chars().count();
        if len > 0 && len + 1 + word_len > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_on_word_boundaries() {
        assert_eq!(wrap("aaaa bbbb cccc dddd", 10), vec!["aaaa bbbb", "cccc dddd"]);
        assert_eq!(wrap("short", 40), vec!["short"]);
        assert_eq!(wrap("", 40), Vec::<String>::new());
    }

    #[test]
    fn rows_fill_the_width() {
        for width in [24, 40, 58] {
            assert_eq!(row(width, "hello").chars().count(), width);
            assert_eq!(right_row(width, "-- me", "-- me").chars().count(), width);
        }
    }
}
