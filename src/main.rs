//! BookBot: a command line tool that analyzes the text of a book.
//!
//! It reports the total number of words and how often each letter appears.
//!
//! # Usage
//!
//! ```text
//! bookbot <path_to_book>
//! ```

mod stats;
mod utilities;

use std::env;
use std::process;

use stats::{chars_dict_to_sorted_list, get_character_counts, get_word_count, text_to_word_vec};
use utilities::{get_book_text, print_report};

/// Reads the book named on the command line and prints a report about it.
///
/// Exits with status 1 if the number of arguments is wrong or the book cannot
/// be read.
fn main() {
    let args: Vec<String> = env::args().collect();

    // Expect the program name followed by exactly one argument.
    if args.len() != 2 {
        eprintln!("Usage: {} <path_to_book>", args[0]);
        process::exit(1);
    }
    let book_path = &args[1];

    let book_text = match get_book_text(book_path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("Could not read '{book_path}': {e}");
            process::exit(1);
        }
    };

    // The words borrow from `book_text`, so no text is copied.
    let book_words = text_to_word_vec(&book_text);

    let word_count = get_word_count(&book_words);

    let sorted_list = chars_dict_to_sorted_list(&get_character_counts(&book_text));

    print_report(book_path, &word_count, &sorted_list);
}
