# GUNDO WIRE

```
LA ▪ EL SEGUNDO CORRIDOR ▪ DEFENSE ▪ SPACE — LIVE WIRE
```

A heavily animated terminal news wire for keeping up with Los Angeles, the
El Segundo hard-tech corridor, and the broader defense & space information
networks. Everything is pulled from **free, keyless sources** — public RSS/Atom
feeds plus the open [Spaceflight News API](https://api.spaceflightnewsapi.net).
No accounts, no API keys, no config.

## Run

```sh
cargo run --release
```

Headless smoke test (fetch every source once and report counts):

```sh
cargo run -- --check
```

Best experienced in a truecolor terminal (iTerm2, Ghostty, kitty, WezTerm,
Alacritty) at ≥ 100×28. Below 100 columns the reader pane folds away and the
feed goes full-width.

## Channels

| # | Channel   | What lands there |
|---|-----------|------------------|
| 1 | ALL       | Everything on the wire, newest first |
| 2 | LA LOCAL  | LAist, LA Times (California), KTLA 5, FOX 11 local |
| 3 | GUNDO     | Any story from any source matching El Segundo corridor signals — El Segundo / Hawthorne / South Bay geography, Space Systems Command, Aerospace Corp, SpaceX, Anduril, Rocket Lab, Varda, Impulse, Castelion, Vandenberg, and friends (marked ⬢) |
| 4 | DEFENSE   | Breaking Defense, Defense News, The War Zone, DefenseScoop, C4ISRNET, War on the Rocks |
| 5 | SPACE     | SpaceNews, Payload, NASA releases, NASASpaceflight, Ars Technica Space, Spaceflight News API |
| 6 | TECH      | Hacker News front page, The Verge, 9to5Mac (Apple), Framework Computer blog, Phoronix + LWN (Linux), Rust Blog + This Week in Rust, ISO C++ Blog, Python Insider + Real Python |

Sources refresh automatically every 5 minutes; stories that arrive after the
first sync flash a `◆NEW` badge.

## Keys

| Key | Action |
|-----|--------|
| `⇥` / `⇧⇥` / `←` `→` / `h` `l` | cycle channels |
| `1`–`6` | jump to channel |
| `j` `k` / `↑` `↓` / `PgUp` `PgDn` / `g` `G` | move through the feed |
| `⏎` / `o` | open story in browser |
| `r` | force a sync of all sources |
| `?` | source diagnostics overlay |
| `q` / `ctrl-c` | quit |

## The animation layer

- boot splash with a column scan-reveal logo, typewriter subtitle, and live
  uplink progress as each source connects
- perpetual headline ticker along the bottom
- pulsing `● LIVE` indicator (degrades to `◐ PARTIAL` if sources are down)
- comet sweep across the header rule
- staggered row reveal on channel switch
- marquee scroll for long titles on the selected row
- typewriter reveal in the INTEL reader pane
- blinking `◆NEW` badges and per-channel `+n` fresh counters
- draining next-sync countdown bar

All animation is a pure function of elapsed time (see `src/anim.rs`), rendered
at ~30 fps by ratatui's cell-diffing, so idle CPU stays low.

## Architecture

```
src/
├── main.rs     entry, event loop, frame pacing, --check mode
├── types.rs    Article / Source / Category / messages
├── sources.rs  feed registry + GUNDO keyword matcher
├── fetch.rs    async fetchers (RSS via feed-rs, SFN JSON), HTML cleanup
├── app.rs      state: tabs, selection, merge/dedup, sync scheduling
├── anim.rs     time-driven animation primitives
└── ui.rs       all rendering
```
