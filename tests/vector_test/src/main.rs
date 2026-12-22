// Copyright 2026 The unicode_categories-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares the answers for every character.
// The first lines of tests/oracle say what is in it.

use unicode_categories::UnicodeCategories;

// The byte for the 28 questions on one category, as tests/oracle writes it.
fn one_of(ch: char) -> u8 {
    let mut found = 0;
    let mut which = 0;
    if ch.is_other_control() {
        found = found + 1;
        which = 0;
    }
    if ch.is_other_format() {
        found = found + 1;
        which = 1;
    }
    if ch.is_other_private_use() {
        found = found + 1;
        which = 2;
    }
    if ch.is_letter_lowercase() {
        found = found + 1;
        which = 3;
    }
    if ch.is_letter_modifier() {
        found = found + 1;
        which = 4;
    }
    if ch.is_letter_other() {
        found = found + 1;
        which = 5;
    }
    if ch.is_letter_titlecase() {
        found = found + 1;
        which = 6;
    }
    if ch.is_letter_uppercase() {
        found = found + 1;
        which = 7;
    }
    if ch.is_mark_spacing_combining() {
        found = found + 1;
        which = 8;
    }
    if ch.is_mark_enclosing() {
        found = found + 1;
        which = 9;
    }
    if ch.is_mark_nonspacing() {
        found = found + 1;
        which = 10;
    }
    if ch.is_number_decimal_digit() {
        found = found + 1;
        which = 11;
    }
    if ch.is_number_letter() {
        found = found + 1;
        which = 12;
    }
    if ch.is_number_other() {
        found = found + 1;
        which = 13;
    }
    if ch.is_punctuation_connector() {
        found = found + 1;
        which = 14;
    }
    if ch.is_punctuation_dash() {
        found = found + 1;
        which = 15;
    }
    if ch.is_punctuation_close() {
        found = found + 1;
        which = 16;
    }
    if ch.is_punctuation_final_quote() {
        found = found + 1;
        which = 17;
    }
    if ch.is_punctuation_initial_quote() {
        found = found + 1;
        which = 18;
    }
    if ch.is_punctuation_other() {
        found = found + 1;
        which = 19;
    }
    if ch.is_punctuation_open() {
        found = found + 1;
        which = 20;
    }
    if ch.is_symbol_currency() {
        found = found + 1;
        which = 21;
    }
    if ch.is_symbol_modifier() {
        found = found + 1;
        which = 22;
    }
    if ch.is_symbol_math() {
        found = found + 1;
        which = 23;
    }
    if ch.is_symbol_other() {
        found = found + 1;
        which = 24;
    }
    if ch.is_separator_line() {
        found = found + 1;
        which = 25;
    }
    if ch.is_separator_paragraph() {
        found = found + 1;
        which = 26;
    }
    if ch.is_separator_space() {
        found = found + 1;
        which = 27;
    }
    if found == 0 {
        b'.'
    } else if found == 1 {
        b'A' + which
    } else {
        b'#'
    }
}

// The bits for the 7 questions on a group.
fn groups_of(ch: char) -> u32 {
    let mut mask = 0;
    if ch.is_other() {
        mask = mask + 1;
    }
    if ch.is_letter() {
        mask = mask + 2;
    }
    if ch.is_mark() {
        mask = mask + 4;
    }
    if ch.is_number() {
        mask = mask + 8;
    }
    if ch.is_punctuation() {
        mask = mask + 16;
    }
    if ch.is_symbol() {
        mask = mask + 32;
    }
    if ch.is_separator() {
        mask = mask + 64;
    }
    mask
}

fn hex(digit: u8) -> u32 {
    if digit >= b'a' { (digit - b'a') as u32 + 10 } else { (digit - b'0') as u32 }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(error) => {
            println!("can't read {}: {}", path, error);
            std::process::exit(2);
        }
    };
    let mut at = 0;
    let (mut characters, mut some, mut failed) = (0, 0, 0);
    for code in 0..0x110000 {
        let ch = match char::from_u32(code) {
            Some(ch) => ch,
            None => continue,
        };
        if at < data.len() && data[at] == b'\n' {
            at += 1;
        }
        if at + 3 > data.len() {
            println!("the file ends before U+{:04X}", code);
            std::process::exit(1);
        }
        let (one, groups) = (one_of(ch), groups_of(ch));
        if data[at] != one || hex(data[at + 1]) * 16 + hex(data[at + 2]) != groups {
            println!("U+{:04X}: {} and {:02x}, but the file has {}{}{}", code, one as char, groups,
                data[at] as char, data[at + 1] as char, data[at + 2] as char);
            failed += 1;
        }
        at += 3;
        characters += 1;
        if one != b'.' {
            some += 1;
        }
    }
    if at + 1 != data.len() {
        println!("the file goes on after the last character");
        failed += 1;
    }
    println!("{} characters, {} of them in a category, 35 questions each", characters, some);
    println!("{} differ from the Rust crate", failed);
    if failed > 0 {
        std::process::exit(1);
    }
}
