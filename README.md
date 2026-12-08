# Mission Director

A dependency-free Rust library for prerequisite-driven mission progression. It models mission locks, completion, ordered unlocks, and cumulative rewards without imposing a particular game engine or UI.

## Features

- Deterministic available-mission queries
- Arbitrary prerequisite sets
- Duplicate registration/completion protection
- XP reward accounting
- Unit tests and runnable example

## Run

```sh
cargo run --example demo
cargo test
```

## Example

```rust
use mission_director::{Mission, MissionDirector};

let mut director = MissionDirector::new();
director.register(Mission::new("intro", "Introduction", &[], 100))?;
director.register(Mission::new("next", "Next mission", &["intro"], 250))?;
assert_eq!(director.available().len(), 1);
director.complete("intro")?;
assert_eq!(director.total_xp(), 100);
# Ok::<(), mission_director::MissionError>(())
```

This is an independent game-development utility and is not affiliated with or endorsed by Rockstar Games.

## License

MIT
