//! Word and character statistics for a book's text.

use std::collections::HashMap;

/// Splits `book_text` into words separated by whitespace.
/// Punctuation stays attached to the word it touches. The returned slices
/// borrow from `book_text`.
pub fn text_to_word_vec(book_text: &str) -> Vec<&str> {
    book_text.split_whitespace().collect()
}

/// Returns the number of words in `word_vec`.
pub fn get_word_count(word_vec: &Vec<&str>) -> usize {
    word_vec.len()
}

/// Counts how often each character appears in `book_text`, ignoring case.
///
/// Every character is counted, including whitespace, digits and punctuation.
pub fn get_character_counts(book_text: &str) -> HashMap<char, usize> {
    let mut counts = HashMap::new();
    for c in book_text.chars() {
        // Lowercasing can produce more than one `char` (for example, 'İ').
        for lower in c.to_lowercase() {
            *counts.entry(lower).or_insert(0) += 1;
        }
    }
    counts
}

/// Converts character counts into a list of `(character, count)` pairs.
///
/// The list is ordered by count, highest first. Characters with equal counts
/// are ordered by their Unicode value, which keeps the output deterministic.
pub fn chars_dict_to_sorted_list(counts: &HashMap<char, usize>) -> Vec<(char, usize)> {
    let mut sorted_list: Vec<(char, usize)> = counts.iter().map(|(&c, &count)| (c, count)).collect();
    // Comparing `b` to `a` sorts the counts in descending order.
    sorted_list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    sorted_list
}
