<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">unicode_categories-rattle</h1>

<p align="center">
  <strong>The general category of a character, proved for every character</strong>
  <br />
  The Rust crate <a href="https://github.com/swgillespie/unicode-categories"><code>unicode_categories</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20unicode__categories%200.1.1-every%20character-blue" alt="tested against unicode_categories 0.1.1: every character" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/swgillespie/unicode-categories"><img src="https://img.shields.io/badge/port%20of-unicode__categories-dea584?logo=rust&amp;logoColor=white" alt="port of: unicode_categories" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!NOTE]
> Like the Rust crate 0.1.1, this library has the data of **Unicode 9.0.0**, from 2016. Characters that later versions
> added have no category here, and a few characters have since changed theirs.

Unicode puts each character into one of 30 general categories: uppercase letter (Lu), decimal digit (Nd), dash
punctuation (Pd) and so on. A tokenizer, a search engine or a text editor asks about them, to tell words from numbers
and from punctuation. This library answers the 28 questions of the Rust crate's trait `UnicodeCategories`, one for each
category that a `char` can have, and the 7 for whole groups, such as `is_letter`. The proof checker unpacks its table for
every character, and compares it with a plain list of ranges.

```rust
use unicode_categories::UnicodeCategories;

assert!('a'.is_letter_lowercase() && 'A'.is_letter_uppercase() && '\n'.is_other_control());
assert!('ǅ'.is_letter_titlecase() && '界'.is_letter_other() && '٣'.is_number_decimal_digit());
assert!('«'.is_punctuation_initial_quote() && '€'.is_symbol_currency() && '\u{2029}'.is_separator_paragraph());
assert!('é'.is_letter() && !'1'.is_letter() && '-'.is_punctuation() && !'\u{E000}'.is_symbol());
```

| Claim | Basis |
|:--|:--|
| For every `char`, each of the 35 methods gives exactly what the [definition](#formal-verification) says, from the category of the range that has the character | **Proved**, with no exception |
| The ranges are those of the Rust crate's tables, which its script made from `UnicodeData.txt` of Unicode 9.0.0 | [**Generated**](#the-definition-is-data) from the crate's source, and not proved |
| All 35 give the same results as the Rust crate | **Tested**, for each of the 1,112,064 characters |
| Three questions on a `char` take 2.2 to 3.4 ns each, and the Rust crate takes 17 to 30 ns | **Measured**, on one machine |

## Features

- **Proved for every character** against a list of 2,953 ranges that a person can read.
- **The whole interface of the Rust crate**: the trait `UnicodeCategories` for `char`, with its 35 methods. Each method is
  also a function of its own, such as `is_letter_uppercase(c)`.
- **Two reads of memory a question.** The Rust crate searches a sorted table of characters, which for `is_letter_other`
  has more than 14,000 entries. Here one small index and one table of 22,400 bytes give the category of any character.
- **Proved laws for callers**: the answers in ASCII, and that no character is in two categories.
- **No `unsafe`.** Each index into a table is proved to be in it, so no check is left in the program.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/unicode_categories-rattle.git
cd unicode_categories-rattle
bazel build //...
bazel run //example

# Write the Rust crate's answers for every character, and compare them with those of the proved program
cargo run --release --manifest-path tests/oracle/Cargo.toml -- $PWD/tests/vectors/all.txt
bazel run //tests/vector_test -- $PWD/tests/vectors/all.txt
```

The first build also checks the proofs of Rattle's standard library, which took about a quarter of an hour on 8 cores.
This library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "unicode_categories_rattle")
local_path_override(module_name = "unicode_categories_rattle", path = "../unicode_categories-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@unicode_categories_rattle//unicode_categories",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`unicode_categories/specs/Lib.antt`](unicode_categories/specs/Lib.antt) and
[`Data.antt`](unicode_categories/specs/Data.antt). A character is its number, and `∷` puts one range in front of a list:

```
value_in [] _ = 0
value_in ((from, to, value) ∷ rest) c = cond (leb from c && leb c to) value (value_in rest c)

category_ranges = [
    (0x0000, 0x001F, Cc), (0x0020, 0x0020, Zs), (0x0021, 0x0023, Po), (0x0024, 0x0024, Sc), …     -- 2,953 ranges
]

category = value_in category_ranges

is_letter_uppercase c = eqb (category c) Lu
is_letter c = is_letter_lowercase c || is_letter_modifier c || is_letter_other c || is_letter_titlecase c || is_letter_uppercase c
```

and so on for the other 26 categories and 6 groups. A character in no range has no category: it is unassigned (Cn), or
a surrogate (Cs), which a `char` can't be. The crate has no question for either, and `is_other` leaves them out.

```mermaid
flowchart LR
    src["<b>unicode_categories/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>unicode_categories/specs</b><br/>the ranges and the questions"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>unicode_categories/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `c.is_letter_uppercase()` and the 27 others on one category | The result is `eqb (category c) Lu`, and so on, for every `char` |
| `c.is_letter()` and the 6 others on a group | The result is the `\|\|` of the questions of the group, for every `char` |

Each of the 35 holds for the trait's method and for the function of the same name. Nothing panics, and every call ends.
[`unicode_categories/specs/Lemmas.antt`](unicode_categories/specs/Lemmas.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `upper_in_ascii`, `lower_in_ascii` | In ASCII, exactly `A` to `Z` are Lu, and `a` to `z` are Ll |
| `digit_in_ascii` | In ASCII, exactly `0` to `9` are Nd |
| `control_in_ascii`, `space_in_ascii` | In ASCII, exactly U+0000 to U+001F and U+007F are Cc, and only the space is Zs |
| `ascii_is_plain` | Each ASCII character is a letter, a number, punctuation, a symbol, a space or a control character |
| `one_category` | No character is in two categories |
| `letter_is_no_number`, `letter_is_no_punctuation` | A letter is neither a number nor punctuation |

[`example`](example) has a function that tells whether a text is a capitalized word, with its contract and proof.

### The definition is data

> [!IMPORTANT]
> Nothing can prove that the list of ranges is the right one. If a range in it is wrong, then the proof is of the wrong
> thing, and the answers are wrong in the same way.

[`tools/generate.py`](tools/generate.py) reads the Rust crate's `src/tables.rs` and `src/lib.rs`, and works out the
category that each method of the crate gives each character. It writes the ranges and the tables of the code from that.
The ranges are thus the crate's data, which its script made from `UnicodeData.txt` of Unicode 9.0.0. They have not been
compared with Unicode's own file, since nothing was downloaded for this port. You can do that. Get `UnicodeData.txt` for
9.0.0 from Unicode, and then:

```bash
python3 -I tools/generate.py CRATE --ucd UnicodeData.txt   # lists the characters whose category differs
python3 -I tools/generate.py CRATE --compare               # says whether the files here are what it would write
```

where `CRATE` is the folder of the crate's source, 0.1.1. The script also checks that the crate's tables are in order,
which its binary search needs, and that no character is in two.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`unicode_categories/src/lib.rt`](unicode_categories/src/lib.rt), and
  [the ranges](#the-definition-is-data).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| Tables and ranges | 677 | 676 | 8 |
| The rest | 414 | 168 | 534 |

Looking a character up in a list of 2,953 ranges one by one, for all 1.1 million of them, would be too much for the proof
checker. It looks the ranges up in a search tree instead, of depth 12, and a lemma says that both give the same. It then
walks along the code's index, one block of 64 characters at a time. A block that has one category throughout needs one
lookup for its whole span. The lemmas for the tree and the walk come from
[unicode-segmentation-rattle](https://github.com/jiayaoqijia/unicode-segmentation-rattle), with a change for the last two
planes, and are 305 of the lines of proof.

## Design

The Rust crate has one sorted table of characters for each category, and a method searches its table. For a few long
ranges, such as the CJK ideographs, it tests the range in code first. This port answers the same questions from one
table:

```mermaid
flowchart LR
    ch["character"] --> where{"where is it?"}
    where -- "below U+40000, or U+E0000 to U+E0FFF" --> index["<b>index</b><br/>a block number for each 64 characters"]
    index --> rows["<b>rows</b><br/>a category byte for each character of a block"]
    where -- "planes 15 and 16" --> co["Co, except the last two of a plane"]
    where -- "anywhere else" --> none["no category"]
    rows --> cat["category"]
    co --> cat
    none --> cat
    cat --> ask["<b>a question</b><br/>one compare, or two for a group"]
    classDef look fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class index,rows look
    class ask done
```

Equal blocks are there only once, so 4,160 blocks of characters need 350 blocks of rows. The categories are numbered so
that each group is one span of numbers: `is_letter` is `Ll ≤ k ≤ Lu`. That makes a group one test, where the Rust crate
does up to seven searches.

## API

| Part | What it is |
|:--|:--|
| `trait UnicodeCategories`, for `char` | The interface of the Rust crate |
| `is_other_control`, `is_other_format`, `is_other_private_use` | Cc, Cf, Co |
| `is_letter_lowercase`, `is_letter_modifier`, `is_letter_other`, `is_letter_titlecase`, `is_letter_uppercase` | Ll, Lm, Lo, Lt, Lu |
| `is_mark_spacing_combining`, `is_mark_enclosing`, `is_mark_nonspacing` | Mc, Me, Mn |
| `is_number_decimal_digit`, `is_number_letter`, `is_number_other` | Nd, Nl, No |
| `is_punctuation_connector`, `is_punctuation_dash`, `is_punctuation_close`, `is_punctuation_final_quote`, `is_punctuation_initial_quote`, `is_punctuation_other`, `is_punctuation_open` | Pc, Pd, Pe, Pf, Pi, Po, Ps |
| `is_symbol_currency`, `is_symbol_modifier`, `is_symbol_math`, `is_symbol_other` | Sc, Sk, Sm, So |
| `is_separator_line`, `is_separator_paragraph`, `is_separator_space` | Zl, Zp, Zs |
| `is_other`, `is_letter`, `is_mark`, `is_number`, `is_punctuation`, `is_symbol`, `is_separator` | The groups |

Each method takes `self` by value and gives a `bool`. The same names are functions of a `char` as well. In the Rust
crate, the group questions are default methods of the trait. Here every method is one that the impl gives, which
changes nothing for a caller.

### What is missing

- A newer version of Unicode. The answers are those of the Rust crate, with the data of 9.0.0.
- A question for unassigned characters (Cn). The Rust crate has none either.
- A `no_std` build, and other systems than x86-64 Linux.

## Use it with an AI model

[`skills/unicode_categories-rattle`](skills/unicode_categories-rattle/SKILL.md) is a skill for Claude Code and other
tools that read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what
each function promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/unicode_categories-rattle
/plugin install unicode_categories-rattle@unicode_categories-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/unicode_categories-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Split a text into words, numbers and punctuation, and prove that each word has only letters.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`unicode_categories/src`](unicode_categories/src) | The code with its contracts, and the tables |
| [`unicode_categories/specs`](unicode_categories/specs) | The ranges, the questions, and laws for callers |
| [`unicode_categories/proofs`](unicode_categories/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes the Rust crate's 35 answers for every character |
| [`tests/vector_test`](tests/vector_test) | The proved program that compares its own answers with them |
| [`tools/generate.py`](tools/generate.py) | Writes the ranges and the tables from the crate's source, or compares them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program gives its 35 answers for each of the 1,112,064 characters, and all are those of the Rust crate 0.1.1:
264,330 characters are in a category, and no character answers yes to two of the 28 questions on one category. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Twelve planted bugs that count, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

| Bug | Where | How the build refused it |
|---|---|---|
| A row of the table makes `A` lowercase | `src/tables.rt` | the table check computes `false` where the definition says `true` |
| The index sends block 3 to the rows of block 13 | `src/tables.rt` | the same |
| `category` takes the wrong block from U+E0000 | `category` | `omega` finds values for which the goal is false |
| `category` gives planes 15 and 16 the category Lo | `category` | the proof gets Co (3) where the code gives Lo (6) |
| `category` gives U+FFFFE private use | `category` | an open goal: `result ≡ specs.category c` with `result = 3` |
| The constant for Lo is that of Lt | `src/lib.rt` | an open goal: `result ≡ specs.is_letter_other c` |
| `is_letter_uppercase` asks for Ll | `is_letter_uppercase` | an open goal |
| `is_letter` leaves out Lu | `is_letter` | an open goal |
| `is_other` takes Ll in | `is_other` | an open goal |
| `is_punctuation` leaves out Pc | `is_punctuation` | an open goal |
| `is_separator` leaves out Zs | `is_separator` | an open goal |
| The method `is_symbol_math` answers `is_symbol_other` | the trait for `char` | an open goal: `result ≡ specs.is_symbol_math (code self)` |

Three more were refused, but they aren't counted, since the refusal shows no value or goal that the bug makes false:
`look_up` reading the byte by 7 bits and not 8, and counting blocks of 32 rows (both refused because the proof of
`look_up` no longer fits), and `category` looking in the table only below U+30000 (refused because a proof names a
step that the bug removed).

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

Three questions on each of 500,000 characters: one category (`is_letter_lowercase`), one with the longest table of the
Rust crate (`is_letter_other`) and a group of seven (`is_punctuation`). This is the time of one question, with the time
to read the character subtracted, and the lower the better. `Rust` is `unicode_categories` 0.1.1, compiled by rustc 1.97
with LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Characters from | Outside ASCII | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|--:|
| a text in UTF-8 | 0 % | **2.19 ns** | 30.06 ns | 17.17 ns |
| | 1 % | **2.16 ns** | 29.71 ns | 26.03 ns |
| | 10 % | **2.28 ns** | 27.59 ns | 18.40 ns |
| | 100 % | **3.42 ns** | 27.22 ns | 29.04 ns |
| an array of `char` | 0 % | **2.43 ns** | 29.09 ns | 27.70 ns |
| | 1 % | **2.51 ns** | 28.64 ns | 19.05 ns |
| | 10 % | **2.79 ns** | 27.50 ns | 19.77 ns |
| | 100 % | **3.34 ns** | 25.17 ns | 30.07 ns |

These are the best of 3 runs of 41 each, on a shared cloud machine (Intel Xeon at 2.2 GHz) that other jobs used at the
same time, so the numbers of the Rust crate vary much. The gap comes from the design: a binary search of up to 14
steps against two reads. The characters outside ASCII are random, and most of them are unassigned. `bazel run //bench`
and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Why Unicode 9.0.0, and not a newer version?

The Rust crate 0.1.1 has that data, and this port gives the same answers. [CONTRIBUTING.md](CONTRIBUTING.md) says what
a move to a newer version takes. The proof would not change.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `unicode_categories` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src/lib.rt`, the questions in `specs/Lib.antt` and the ranges in
`specs/Data.antt`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //unicode_categories:unicode_categories.dev` is faster than a
build and lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/unicode_categories-rattle/security/advisories/new), and not in a public
issue. [SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does, and
so does a wrong range in the definition. [RustSec](https://rustsec.org) has no advisory for the Rust crate.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

unicode_categories-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use,
study, change and share it. If you distribute a program that contains it, that program has to be under a compatible
license, with its source.

The interface and the data are those of [`unicode_categories`](https://github.com/swgillespie/unicode-categories) by
Sean Gillespie, which is under the MIT or Apache-2.0 license, as you choose. Its data is from the Unicode Character
Database, copyright (c) Unicode, Inc., under the terms in [`licenses/unicode_categories`](licenses/unicode_categories).
Neither the author of the crate nor Unicode has a part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes
from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
