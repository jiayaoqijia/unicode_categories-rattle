---
name: unicode_categories-rattle
description: "Use unicode_categories-rattle, the Unicode general category of a character for Rattle, proved for every character. Use when Rattle code (.rt files) has to tell letters, digits, punctuation, symbols, marks or spaces apart, such as in a tokenizer, a search index or an editor, when porting Rust code that uses the `unicode_categories` crate, or when a proof has to say what kind of character something is."
license: GPL-3.0-only
---

# unicode_categories-rattle

The general category of a character, with the data of Unicode 9.0.0, as the Rust crate `unicode_categories` 0.1.1 has
it. The contracts are proved for every character, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `unicode_categories-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/unicode_categories-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "unicode_categories_rattle")
   local_path_override(module_name = "unicode_categories_rattle", path = "../unicode_categories-rattle")
   ```

3. Add `"@unicode_categories_rattle//unicode_categories"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use unicode_categories::UnicodeCategories;

'A'.is_letter_uppercase()        // true
'ǅ'.is_letter_titlecase()        // true
'٣'.is_number_decimal_digit()    // true
'-'.is_punctuation()             // true: a group
'\u{E000}'.is_other_private_use() // true
```

- **Each takes a `char`**, not a byte and not a text. For a text, use `text.chars()`.
- **28 questions name one category** (`is_letter_uppercase` is Lu, `is_symbol_math` is Sm, ...), and **7 name a group**:
  `is_other` (Cc, Cf, Co), `is_letter`, `is_mark`, `is_number`, `is_punctuation`, `is_symbol`, `is_separator`.
- **Unassigned characters (Cn) answer no to all 35**, also to `is_other`.
- **The data is Unicode 9.0.0.** Characters added later have no category here, as in the Rust crate.
- The same names are also plain functions: `unicode_categories::is_letter(c)`.

## Prove with it

`Rattle.unicode_categories.specs` has the definitions, on the number of a character:

| Word | Meaning |
|:--|:--|
| `category c` | The number of the category, as `specs.Data` numbers them (`Lu`, `Nd`, ...), or 0 for none |
| `is_letter_uppercase c` and the others | A `Bool`: `eqb (category c) Lu`, or the `\|\|` of a group |
| `category_ranges` | The list of ranges. A tactic sees it only with `unfolding category category_ranges`, and seldom needs it |

After `let b = c.is_letter_uppercase()`, the fact is
`known.is_letter_uppercase.ensures.value : result ≡ specs.is_letter_uppercase (code self)`, where `code` is the number
of the `char`, so the same as `is_letter_uppercase c`.

`Rattle.unicode_categories.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `upper_in_ascii c small` | `is_letter_uppercase c ≡ (leb 65 c && leb c 90)`, for `small : c < 128` |
| `lower_in_ascii`, `digit_in_ascii`, `control_in_ascii`, `space_in_ascii` | The same for Ll, Nd, Cc and Zs |
| `ascii_is_plain c small` | An ASCII character is a letter, number, punctuation, symbol, space or control character |
| `one_category c j k apart` | `eqb (category c) j && eqb (category c) k ≡ false` when `j ≢ k` |
| `letter_is_no_number`, `letter_is_no_punctuation` | A letter is neither |

Don't let the proof checker unfold the ranges for an unknown character: it can't compute `category` there, and the terms
get large. For a fixed character, `refl` with `unfolding category category_ranges` works.

[`example`](../../example) proves that a loop over `text.chars()` tells exactly the capitalized words. Its
[invariant](../../example/proofs/Invariants.antt) says that the characters that are left decide the answer, and
[`first_of`](../../example/proofs/Lib.antt) turns a step of `next` into a step of `characters_of`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes a quarter of an hour or more on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
