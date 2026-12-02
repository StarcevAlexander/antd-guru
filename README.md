# antd-guru

**Ant Design 5-style design token engine for Rust** — the seed → alias token chain, the antd color palette algorithm (10 steps derived from a seed color), light/dark theme derivation and the `message`/`notification` queue models with keys, in-place updates, placements and max-count eviction. Zero dependencies.

## Install

```toml
[dependencies]
antd-guru = "0.1"
```

The crate has no dependencies.

## Palette algorithm

```rust
use antd_guru::{Rgb, generate_palette, palette_hex};

let seed = Rgb::from_hex("#1677ff").unwrap();
let palette = generate_palette(seed);
assert_eq!(palette[5], seed);          // step 6 keeps the seed
assert_eq!(palette_hex(seed, 3), "#69b1ff");
```

Steps 1–5 lighten the seed, steps 7–10 darken it — the ladder antd components consume (`hover` = step 5, `active` = step 7).

## Token chain

```rust
use antd_guru::{SeedToken, derive_alias};

let mut seed = SeedToken::default();     // antd blue
seed.dark = true;
let alias = derive_alias(&seed);
assert_eq!(alias.color_bg_container, "#1f1f1f");
```

`derive_alias` turns a [`SeedToken`] into the [`AliasToken`] surface components use: primary/hover/active colors, success/warning/error, backgrounds, text tiers and borders, switched by the dark flag.

## Message and notification models

```rust
use antd_guru::{MessageQueue, NotificationQueue, Placement};

let mut messages = MessageQueue::new();
let key = messages.info("hello");
messages.success("done");

let mut notices = NotificationQueue::new().with_max_count(2).with_placement(Placement::TopRight);
let id = notices.info("title", "body");
notices.update(&id, "replaced", "body2");
notices.close(&id);
```

Same-key pushes update in place (antd `key` semantics); the notification stack evicts its oldest entry over `max_count`.

## What is verified

Unit tests cover hex parsing and round-trips, palette ordering (lighten then darken), seed-at-step-6 invariants, dark-theme surface switching, message key auto-assignment and updates, notification eviction and placements.
