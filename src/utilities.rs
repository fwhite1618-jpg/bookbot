//! File input and report output.

use std::io;
use std::fs;

/// Reads the whole file at `path_to_file` into a string.
///
/// # Errors
///
/// Returns an error if the file cannot be read or is not valid UTF-8.
pub fn get_book_text(path_to_file: &str) -> io::Result<String> {
    fs::read_to_string(path_to_file)
}

/// Prints the analysis report to standard output.
///
/// Entries in `sorted_list` are printed in the order given. Non-alphabetic
/// characters are skipped.
pub fn print_report(book_path: &str, word_count: &usize, sorted_list: &Vec<(char, usize)>) {
    println!("============ BOOKBOT ============");
    println!("Analyzing book found at {}", book_path);
    println!("----------- Word Count ----------");
    println!("Found {} total words", word_count);
    println!("--------- Character Count -------");
    for &(c, count) in sorted_list {
        if c.is_alphabetic() {
            println!("{}: {}", c, count);
        }
    }
    println!("============= END ===============")
}
