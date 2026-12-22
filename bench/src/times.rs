// Copyright 2026 The unicode_categories-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times three questions on each character of a text, and then on each of the same characters in an array: one category
// (Ll), one category with a long table (Lo), and a group of seven (punctuation). A loop that only reads the characters
// is timed too, and subtracted for the time of a call. This file also compiles against the Rust crate
// `unicode_categories`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;
use unicode_categories::UnicodeCategories;

const COUNT: usize = 500000;
const RUNS: usize = 41;

struct Random {
    state: u64,
}

impl Random {
    fn below(&mut self, end: u32) -> u32 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.state >> 32) * end as u64 >> 32) as u32
    }
}

// Characters that are outside ASCII with this chance, and are then any of the others.
fn characters(percent: u32) -> String {
    let mut random = Random { state: 20261220 };
    let mut text = String::new();
    let mut count = 0;
    while count < COUNT {
        let code = if random.below(100) < percent { 0x80 + random.below(0x110000 - 0x80) } else { random.below(0x80) };
        if let Some(ch) = char::from_u32(code) {
            text.push(ch);
            count += 1;
        }
    }
    text
}

// `base` is the time of a loop that only reads, and `both` that of one that also asks the three questions.
fn report(percent: u32, from: &str, base: u64, both: u64) {
    let per_call = both.saturating_sub(base) * 1000 / (3 * COUNT as u64);
    let (reading, all) = (base * 1000 / COUNT as u64, both * 1000 / COUNT as u64);
    println!(
        "{:>3} % outside ASCII, {:<5} {}.{:03} ns a call, {}.{:03} ns a character, {}.{:03} ns of it to read",
        percent, from, per_call / 1000, per_call % 1000, all / 1000, all % 1000, reading / 1000, reading % 1000
    );
}

fn one(percent: u32) {
    let text = characters(percent);
    let (mut base, mut both) = (u64::MAX, u64::MAX);
    for _ in 0..RUNS {
        let start = Instant::now();
        for ch in black_box(&text).chars() {
            black_box(ch);
        }
        base = base.min(start.elapsed().as_nanos() as u64);

        let start = Instant::now();
        for ch in black_box(&text).chars() {
            black_box(ch.is_letter_lowercase());
            black_box(ch.is_letter_other());
            black_box(ch.is_punctuation());
        }
        both = both.min(start.elapsed().as_nanos() as u64);
    }
    report(percent, "text", base, both);

    let mut list: Vec<char> = Vec::new();
    for ch in text.chars() {
        list.push(ch);
    }
    let (mut base, mut both) = (u64::MAX, u64::MAX);
    for _ in 0..RUNS {
        let start = Instant::now();
        for &ch in black_box(&list).iter() {
            black_box(ch);
        }
        base = base.min(start.elapsed().as_nanos() as u64);

        let start = Instant::now();
        for &ch in black_box(&list).iter() {
            black_box(ch.is_letter_lowercase());
            black_box(ch.is_letter_other());
            black_box(ch.is_punctuation());
        }
        both = both.min(start.elapsed().as_nanos() as u64);
    }
    report(percent, "array", base, both);
}

pub fn all() {
    one(0);
    one(1);
    one(10);
    one(100);
}
