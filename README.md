# bookbot

A command line tool, written in Rust, that analyzes the text of a book. It reports the total number of words and how often each letter appears.

## Requirements

[Rust and Cargo](https://www.rust-lang.org/tools/install), version 1.85 or newer (the project uses the 2024 edition). There are no third-party dependencies.

## Usage

From the project folder:

```sh
cargo run --release -- books/frankenstein.txt
```

To install `bookbot` as a command you can run from any folder:

```sh
cargo install --path .
bookbot path/to/book.txt
```

## Example output

The first lines of the report for Frankenstein:

```text
============ BOOKBOT ============
Analyzing book found at books/frankenstein.txt
----------- Word Count ----------
Found 75767 total words
--------- Character Count -------
e: 44538
t: 29493
a: 25894
o: 24494
i: 23927
...
```

## How it counts

- **Words** are runs of text separated by whitespace, so punctuation stays part of the word it touches.
- **Letters** are counted without regard to case. Spaces, digits and punctuation are left out of the report.
- **Order** is from most to least frequent. Letters with equal counts are listed in Unicode order.

The input file must be valid UTF-8.

## Sample books

The `books/` folder holds three [Project Gutenberg](https://www.gutenberg.org) texts:

- `frankenstein.txt`
- `mobydick.txt`
- `prideandprejudice.txt`

Each file includes Project Gutenberg's header and license text, which are counted along with the book itself.

## Project layout

| File | Contents |
|---|---|
| `src/main.rs` | Argument handling and program flow |
| `src/stats.rs` | Word and letter statistics |
| `src/utilities.rs` | File reading and report output |
