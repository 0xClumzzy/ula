# ula ♡

> A short quote from hackers, philosophers and psychologists, every time you
> open a terminal.

A fastfetch-style splash for your shell: the `ula` wordmark and one quote in a
little framed card, in the same pastel truecolor as [hug](../hug) and
[hippo](../hippo). No network, no accounts, no config.

```
  ♡ ula

  ╭─ ❝ quote ────────────── writer ╮
  │                                │
  │  Forever is composed of nows.  │
  │                                │
  │            -- Emily Dickinson  │
  ╰────────────────────────────────╯
```

## Install

One line:

```bash
curl -fsSL https://raw.githubusercontent.com/0xClumzZy/ula/main/install.sh | sh
```

From a checkout:

```bash
./install.sh                  # installs to ~/.local/bin
./install.sh --prefix /usr/local
./install.sh --uninstall
```

Or straight through cargo: `cargo install --path .`

## Hook it into your shell

`ula --hook` prints the snippet. Add this line to the end of `~/.zshrc` or
`~/.bashrc`:

```bash
command -v ula >/dev/null && ula
```

Every new terminal then opens with a quote.

## Usage

```bash
ula                        # a random quote, as a splash
ula philosopher            # a random quote from one category
ula -c psychologist
ula --plain                # one bare line, for scripts: quote -- author
ula --list                 # everything in the collection
ula --list -c hacker
ula --add "One man's constant is another man's variable." \
     --author "Alan Perlis" -c hacker
ula --no-color
ula --hook
```

Categories: `hacker`, `philosopher`, `psychologist`, `artist`, `writer`
(aliases like `hackers`, `philosophy`, `psych`, `rapper`, `poet`, `story` work
too).

## Where the quotes live

- The built-in collection is `quotes.txt`, compiled into the binary.
- Your own additions go to `$XDG_DATA_HOME/ula/quotes.txt`
  (`~/.local/share/ula/quotes.txt`) via `ula --add`.

Both use the same plain format, one quote per line:

```
category | author | quote
```

Colors are truecolor ANSI, automatically off when the output is not a
terminal, when `NO_COLOR` is set, or with `--no-color`. Long quotes wrap to your
terminal width.

## Uninstall

```bash
./install.sh --uninstall
# or, if you installed with cargo:
cargo uninstall ula
```
