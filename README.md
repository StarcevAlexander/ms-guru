# ms-guru

**ms-style duration parsing and formatting for Rust** — strings like `2d`, `1.5h`, `-3m` to milliseconds and back, with long-form formatting (`2 days`), unit round trips and negatives. Zero dependencies.

## Install

```toml
[dependencies]
ms-guru = "0.1"
```

## Use

```rust,ignore
use ms_guru::{format, parse};

assert_eq!(parse("2d"), Some(172_800_000));
assert_eq!(format(172_800_000, true), "2 days");
```

## What is covered

- **Parse**: all units (ms/s/m/h/d/w/y), fractional values, spaces, negatives; invalid input returns `None`.
- **Format**: shortest unit with exact division, long-form singular/plural, one-decimal fractions, negatives.
- **Round trips**: every formatted value parses back to the same milliseconds.
