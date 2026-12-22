# Copyright 2026 The unicode_categories-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

"""Makes the data of the definition, and the tables of the code, from the Rust crate unicode_categories 0.1.1.

    python3 -I tools/generate.py CRATE            writes the three files that are named below
    python3 -I tools/generate.py CRATE --compare  writes nothing, and says whether they are what it would write
    python3 -I tools/generate.py CRATE --ucd UnicodeData.txt
                                                  writes nothing, and lists the characters whose category in the
                                                  crate differs from the file's (give the file of Unicode 9.0.0)

CRATE is the folder of the crate's source, with src/lib.rs and src/tables.rs. The crate answers each question by a
search in one of its tables, and for a few long ranges by a test in src/lib.rs. This program reads both.

It writes
  unicode_categories/specs/Data.antt      the category of each range of characters, which the definition rests on
  unicode_categories/proofs/Evens.antt    which blocks of the code's table have one category throughout
  unicode_categories/src/tables.rt        the tables that the code reads

The proof checker compares the last two with the first, so nothing rests on this program but the data itself: that
specs/Data.antt has what the crate's tables have.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent / "unicode_categories"
# The characters that the tables have. Planes 15 and 16 are left to the code, and all others have no category.
COVERED = [(0, 0x40000), (0xE0000, 0xE1000)]
BLOCK = 64
WIDTH = 120

# The categories, in the order of their numbers. 0 is none of them.
NAMES = ["None", "Cc", "Cf", "Co", "Ll", "Lm", "Lo", "Lt", "Lu", "Mc", "Me", "Mn", "Nd", "Nl", "No", "Pc", "Pd", "Pe",
         "Pf", "Pi", "Po", "Ps", "Sc", "Sk", "Sm", "So", "Zl", "Zp", "Zs"]
# The crate's methods, and the category of each.
METHODS = {
    "is_other_control": "Cc", "is_other_format": "Cf", "is_other_private_use": "Co", "is_letter_lowercase": "Ll",
    "is_letter_modifier": "Lm", "is_letter_other": "Lo", "is_letter_titlecase": "Lt", "is_letter_uppercase": "Lu",
    "is_mark_spacing_combining": "Mc", "is_mark_enclosing": "Me", "is_mark_nonspacing": "Mn",
    "is_number_decimal_digit": "Nd", "is_number_letter": "Nl", "is_number_other": "No",
    "is_punctuation_connector": "Pc", "is_punctuation_dash": "Pd", "is_punctuation_close": "Pe",
    "is_punctuation_final_quote": "Pf", "is_punctuation_initial_quote": "Pi", "is_punctuation_other": "Po",
    "is_punctuation_open": "Ps", "is_symbol_currency": "Sc", "is_symbol_modifier": "Sk", "is_symbol_math": "Sm",
    "is_symbol_other": "So", "is_separator_line": "Zl", "is_separator_paragraph": "Zp", "is_separator_space": "Zs",
}

# ---- The crate


def read_crate(crate):
    """The category of every character, as the crate's methods answer."""
    tables = {}
    text = (crate / "src" / "tables.rs").read_text(encoding="utf-8")
    for name, body in re.findall(r"pub static (\w+) : &'static \[char\] = &\[(.*?)\];", text, re.S):
        tables[name] = [int(it, 16) for it in re.findall(r"'\\u\{([0-9A-Fa-f]+)\}'", body)]
    code = (crate / "src" / "lib.rs").read_text(encoding="utf-8")
    impl = code[code.index("impl UnicodeCategories for char"):]
    values = [0] * 0x110000
    seen = set()
    for method, body in re.findall(r"fn (is_\w+)\(self\) -> bool \{(.*?)\n    \}", impl, re.S):
        number = NAMES.index(METHODS[method])
        seen.add(method)
        chars = []
        for first, last in re.findall(r"'\\u\{([0-9A-F]+)\}'\.\.\.'\\u\{([0-9A-F]+)\}' => true", body):
            chars += range(int(first, 16), int(last, 16) + 1)
        table = re.findall(r"tables::(\w+)", body)
        if len(table) != 1:
            sys.exit(f"{method} has no table")
        if tables[table[0]] != sorted(set(tables[table[0]])):
            sys.exit(f"{table[0]} is not in order, so the crate's binary search may miss")
        chars += tables[table[0]]
        for c in chars:
            if values[c] not in (0, number):
                sys.exit(f"U+{c:04X} is in two categories")
            values[c] = number
    if seen != set(METHODS):
        sys.exit(f"lib.rs lacks {set(METHODS) - seen}")
    return values


def ranges(values):
    found = []
    for c, value in enumerate(values):
        if value == 0:
            continue
        if found and found[-1][1] == c - 1 and found[-1][2] == value:
            found[-1] = (found[-1][0], c, value)
        else:
            found.append((c, c, value))
    return found


def read_ucd(path):
    """The general category of every character, from UnicodeData.txt, with Cn and Cs as none."""
    values = [0] * 0x110000
    first = None
    for line in path.read_text(encoding="utf-8").splitlines():
        fields = line.split(";")
        code, name, category = int(fields[0], 16), fields[1], fields[2]
        number = NAMES.index(category) if category in NAMES else 0
        if name.endswith(", First>"):
            first = code
            continue
        start = first if name.endswith(", Last>") else code
        first = None
        for c in range(start, code + 1):
            values[c] = number
    return values


# ---- The code's tables


def pack(rows):
    """The number of each block of 64 characters, the blocks, and the rows of the blocks that have just one.

    Blocks 0 and 1 are ASCII. Those with the same row throughout are next, the first all zeros, and then all others.
    """
    found = [rows[start:start + BLOCK] for first, end in COVERED for start in range(first, end, BLOCK)]
    even = [0] + sorted({block[0] for block in found if len(set(block)) == 1} - {0})
    blocks = [found[0], found[1]] + [[row] * BLOCK for row in even]
    number = {tuple(block): i for i, block in enumerate(blocks)}
    index = []
    for block in found:
        if tuple(block) not in number:
            number[tuple(block)] = len(blocks)
            blocks.append(block)
        index.append(number[tuple(block)])
    return index, [row for block in blocks for row in block], even


def outside(values):
    """What the code gives for the characters that the tables leave out."""
    for c in range(0x110000):
        if any(first <= c < end for first, end in COVERED):
            continue
        expected = NAMES.index("Co") if c >= 0xF0000 and c % 0x10000 < 0xFFFE else 0
        if values[c] != expected:
            sys.exit(f"U+{c:04X} is outside the tables, and the code would give it the wrong category")


# ---- Writing


def lines(items, indent="    "):
    out, line = [], indent[:-1]
    for i, item in enumerate(items):
        item = " " + item + ("," if i + 1 < len(items) else "")
        if len(line + item) > WIDTH:
            out.append(line)
            line = indent[:-1]
        line += item
    return "\n".join(out + [line])


HEAD = """{c} Copyright 2026 The unicode_categories-rattle Authors
{c} SPDX-License-Identifier: GPL-3.0-only{data}

"""


def eights(rows):
    """Eight rows in each number, the first in its lowest byte. A proof can't see a table of more than 10,000 numbers."""
    return [sum(row << 8 * i for i, row in enumerate(rows[at:at + 8])) for at in range(0, len(rows), 8)]


def depth(count):
    d = 0
    while (1 << d) - 1 < count:
        d += 1
    return d


def make(crate):
    values = read_crate(crate)
    outside(values)
    found = ranges(values)
    index, rows, even = pack(values)
    data = HEAD.format(c="--", data=" AND (MIT OR Apache-2.0)")
    data += ("-- By `tools/generate.py`, from the tables of the Rust crate unicode_categories 0.1.1, which its script made\n"
             "-- from UnicodeData.txt of Unicode 9.0.0. The category of each range of characters. A character in no range\n"
             "-- has none: it is unassigned (Cn) or a surrogate (Cs), which the crate has no method for.\n\n")
    data += "from Prim.Native.Nat use ℕ\nfrom std.List use List, [], ◌∷◌\n\n"
    data += "-- The categories, with their numbers.\n"
    data += "\n".join(f"abbrev pub {name} : ℕ\n{name} = {i}" for i, name in enumerate(NAMES) if i) + "\n\n"
    data += f"-- The ranges, in order: first character, last character, category. A tree for them has depth {depth(len(found))}.\n"
    data += "unfoldable pub category_ranges : List (ℕ × ℕ × ℕ)\ncategory_ranges = [\n"
    data += lines([f"(0x{a:04X}, 0x{b:04X}, {NAMES[v]})" for a, b, v in found]) + "\n  ]\n"
    evens = HEAD.format(c="--", data="")
    evens += "-- By `tools/generate.py`. The categories of the blocks 2 and on of the code's table, which have one throughout.\n\n"
    evens += "from Prim.Native.Nat use ℕ\nfrom std.List use List, [], ◌∷◌\n\n"
    evens += f"abbrev pub even_rows : List ℕ\neven_rows = [\n{lines([str(it) for it in even])}\n  ]\n\n"
    evens += f"abbrev pub blocks : ℕ\nblocks = {len(rows) // BLOCK}\n"
    code = HEAD.format(c="//", data=" AND (MIT OR Apache-2.0)")
    code += ("//! The tables, by `tools/generate.py` from those of the Rust crate unicode_categories 0.1.1. The proof checker\n"
             "//! compares them with the definition.\n\n")
    code += ("/// For each block of 64 characters below U+40000, and then from U+E0000 on and below U+E1000: where its 64\n"
             "/// categories start in `ROWS`, in blocks.\n")
    code += f"pub(crate) static INDEX: [u16; {len(index)}] = [\n{lines([str(it) for it in index])}\n];\n\n"
    code += "/// The category of each character of each block, eight in a number, the first in its lowest byte.\n"
    code += f"pub(crate) static ROWS: [u64; {len(rows) // 8}] = [\n{lines([f'0x{it:016X}' for it in eights(rows)])}\n];\n"
    return {
        ROOT / "specs" / "Data.antt": data,
        ROOT / "proofs" / "Evens.antt": evens,
        ROOT / "src" / "tables.rt": code,
    }, found, len(index), len(rows)


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    crate = pathlib.Path(sys.argv[1])
    if "--ucd" in sys.argv:
        ours = read_crate(crate)
        theirs = read_ucd(pathlib.Path(sys.argv[sys.argv.index("--ucd") + 1]))
        differ = [c for c in range(0x110000) if ours[c] != theirs[c]]
        for c in differ[:50]:
            print(f"U+{c:04X}: the crate says {NAMES[ours[c]]}, the file {NAMES[theirs[c]]}")
        print(f"{len(differ)} characters differ")
        sys.exit(1 if differ else 0)
    files, found, blocks, rows = make(crate)
    if "--compare" in sys.argv:
        stale = [str(path) for path, text in files.items() if path.read_text(encoding="utf-8") != text]
        print("\n".join(stale) if stale else "all files are as this program writes them")
        sys.exit(1 if stale else 0)
    for path, text in files.items():
        path.write_text(text, encoding="utf-8")
    print(f"{len(found)} ranges, an index of {blocks}, {rows // BLOCK} blocks of rows")


if __name__ == "__main__":
    main()
