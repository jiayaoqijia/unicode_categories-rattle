// Copyright 2026 The unicode_categories-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes the answers of the Rust crate `unicode_categories` 0.1.1 for every character, for the vector test.
//!
//! It takes the path of the file, and creates the folder if need be. Each of the 1,112,064 characters has three
//! bytes, in the order of the code points. The first says which of the 28 questions on one category is true: `A` for
//! the first in `QUESTIONS`, `B` for the next and so on, `.` for none and `#` for more than one. The other two are a
//! number in hex, with bit k set if the group question k of `GROUPS` is true. A line break follows each 64 characters.

use std::path::Path;
use unicode_categories::UnicodeCategories;

/// The 28 questions, in the order of the file.
fn questions(ch: char) -> [bool; 28] {
    [
        ch.is_other_control(),
        ch.is_other_format(),
        ch.is_other_private_use(),
        ch.is_letter_lowercase(),
        ch.is_letter_modifier(),
        ch.is_letter_other(),
        ch.is_letter_titlecase(),
        ch.is_letter_uppercase(),
        ch.is_mark_spacing_combining(),
        ch.is_mark_enclosing(),
        ch.is_mark_nonspacing(),
        ch.is_number_decimal_digit(),
        ch.is_number_letter(),
        ch.is_number_other(),
        ch.is_punctuation_connector(),
        ch.is_punctuation_dash(),
        ch.is_punctuation_close(),
        ch.is_punctuation_final_quote(),
        ch.is_punctuation_initial_quote(),
        ch.is_punctuation_other(),
        ch.is_punctuation_open(),
        ch.is_symbol_currency(),
        ch.is_symbol_modifier(),
        ch.is_symbol_math(),
        ch.is_symbol_other(),
        ch.is_separator_line(),
        ch.is_separator_paragraph(),
        ch.is_separator_space(),
    ]
}

/// The 7 questions on a group of categories.
fn groups(ch: char) -> [bool; 7] {
    [
        ch.is_other(),
        ch.is_letter(),
        ch.is_mark(),
        ch.is_number(),
        ch.is_punctuation(),
        ch.is_symbol(),
        ch.is_separator(),
    ]
}

fn main() {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("name the file to write");
        std::process::exit(2);
    };
    let mut text = String::new();
    for (i, ch) in ('\0'..=char::MAX).enumerate() {
        if i > 0 && i % 64 == 0 {
            text.push('\n');
        }
        let answers = questions(ch);
        let count = answers.iter().filter(|&&it| it).count();
        text.push(match count {
            0 => '.',
            1 => (b'A' + answers.iter().position(|&it| it).unwrap() as u8) as char,
            _ => '#',
        });
        let mask = groups(ch).iter().enumerate().map(|(k, &it)| (it as u32) << k).sum::<u32>();
        text.push_str(&format!("{mask:02x}"));
    }
    text.push('\n');
    let path = Path::new(&path);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).expect("can't create the folder");
    }
    std::fs::write(path, text).expect("can't write the file");
}
