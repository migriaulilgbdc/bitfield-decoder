# bitfield-decoder

A small CLI for turning an integer into the named fields defined by a bitmask spec. It is handy when reading packed status words from nginx logs or other text formats that carry bit flags.

## Behavior

- Bare names consume the next available bit, starting at bit 0: `a,b,c,d` maps to `1,2,4,8`.
- Explicit masks use `name=mask`, where mask can be decimal, `0x` hex, or `0b` binary.
- Values use the same number syntax and may contain underscores for readability.
- Matching fields print as `name=value`; fields whose mask does not match are omitted.
- Duplicate names, empty entries, invalid names, and malformed masks fail with exit code 2.
- Output is line-oriented so it can be piped into `awk`, `cut`, or a shell loop.

## Usage

```sh
cargo run -- 11 --fields a,b,c,d
```

Output:

```text
a=1
b=2
d=8
```

Explicit masks:

```sh
cargo run -- 0b1010 --fields read=0x2,write=0x4,exec=0x8
```

This prints `read=2` and `exec=8`; `write` is absent because bit 2 is not set.

## Caveats

- A field mask is only checked for overlap with the value; multi-bit fields report the masked value, not a boolean.
- The parser does not support ranges or labels with spaces.
- Bare fields stop at bit 63; larger automatic positions are rejected.

## Tests

```sh
cargo test
```
