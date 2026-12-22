# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `unicode_categories`

By Sean Gillespie, under the [MIT](licenses/unicode_categories/LICENSE-MIT) or
[Apache-2.0](licenses/unicode_categories/LICENSE-APACHE) license, as you choose. Its data is from Unicode, as the next
section says.

| Files | Follow |
|:--|:--|
| `unicode_categories/src/lib.rt` | The interface of version 0.1.1, in its `src/lib.rs`. The code is new |
| `unicode_categories/specs/Data.antt` | The ranges are those of its `src/tables.rs` and of the ranges in its `src/lib.rs`, written in another form |
| `unicode_categories/src/tables.rt` | The same data, packed in another way |
| `tools/generate.py` | Reads the crate's two files. The names of the tables follow its `scripts/unicode.py`. The code is new |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it.

## The Unicode Character Database

Copyright (c) 1991-2023 Unicode, Inc. The crate's data is the general category of each character in `UnicodeData.txt`
of version 9.0.0. [`licenses/unicode_categories/LICENSE-UNICODE`](licenses/unicode_categories/LICENSE-UNICODE) has
Unicode's license for its data files.

| Files | Have |
|:--|:--|
| `unicode_categories/specs/Data.antt` | The general categories of Unicode 9.0.0, without Cn and Cs |
| `unicode_categories/src/tables.rt` | The same data, packed |

The data came by way of the Rust crate, and no file of Unicode is in this repository. A program that contains the
tables contains that data. Unicode and the Unicode Logo are registered trademarks of Unicode, Inc.

## unicode-segmentation-rattle and unicode-normalization-rattle

`unicode_categories/specs/Laws/Trees.antt` and `unicode_categories/specs/Laws/Table.antt` are from
[unicode-segmentation-rattle](https://github.com/jiayaoqijia/unicode-segmentation-rattle), whose first part of
`Trees.antt` came from [unicode-normalization-rattle](https://github.com/jiayaoqijia/unicode-normalization-rattle). Both
are under the GPL-3.0, like this repository. `Table.antt` was changed to stop below U+F0000. The way that
`tools/generate.py` packs the tables follows that repository's `tools/generate.py`.

## The random numbers of the benchmark

`bench/src/times.rs`, from [unicode-ident-rattle](https://github.com/jiayaoqijia/unicode-ident-rattle), has a linear
congruential generator with the multiplier and the increment that Donald Knuth gives for MMIX.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
