//! Small time-driven animation helpers. Everything here is a pure function of
//! elapsed time so the render loop stays stateless.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use std::time::Duration;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub const SPINNER: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

pub fn spinner(elapsed: Duration) -> char {
    SPINNER[(elapsed.as_millis() / 80) as usize % SPINNER.len()]
}

/// 0..1 sine pulse with the given period.
pub fn pulse01(elapsed: Duration, period_ms: u64) -> f32 {
    let t = elapsed.as_millis() as f32 / period_ms as f32;
    0.5 + 0.5 * (t * std::f32::consts::TAU).sin()
}

/// Square-wave blink: true for the first half of each period.
pub fn blink(elapsed: Duration, period_ms: u64) -> bool {
    (elapsed.as_millis() / (period_ms as u128 / 2)).is_multiple_of(2)
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::Rgb(
        (a.0 as f32 + (b.0 as f32 - a.0 as f32) * t) as u8,
        (a.1 as f32 + (b.1 as f32 - a.1 as f32) * t) as u8,
        (a.2 as f32 + (b.2 as f32 - a.2 as f32) * t) as u8,
    )
}

/// Per-character color shimmer that drifts across the text over time.
pub fn shimmer_spans(
    text: &str,
    elapsed: Duration,
    base: (u8, u8, u8),
    hi: (u8, u8, u8),
) -> Vec<Span<'static>> {
    let t = elapsed.as_secs_f32();
    text.chars()
        .enumerate()
        .map(|(i, c)| {
            let phase = 0.5 + 0.5 * (i as f32 * 0.55 - t * 3.2).sin();
            Span::styled(
                c.to_string(),
                Style::default()
                    .fg(lerp_rgb(base, hi, phase))
                    .add_modifier(Modifier::BOLD),
            )
        })
        .collect()
}

/// A horizontal rule of `─` with a bright "comet" sweeping across it.
pub fn comet_rule(width: usize, elapsed: Duration, faint: (u8, u8, u8), bright: (u8, u8, u8)) -> Vec<Span<'static>> {
    if width == 0 {
        return vec![];
    }
    let t = elapsed.as_secs_f32();
    let head = (t * 28.0) % (width as f32 + 24.0) - 12.0;
    (0..width)
        .map(|x| {
            let d = (x as f32 - head).abs();
            let glow = (1.0 - d / 10.0).clamp(0.0, 1.0).powi(2);
            Span::styled("─".to_string(), Style::default().fg(lerp_rgb(faint, bright, glow)))
        })
        .collect()
}

/// Truncate/pad `s` to exactly `width` display cells.
pub fn fit(s: &str, width: usize) -> String {
    let mut out = String::new();
    let mut w = 0;
    for c in s.chars() {
        let cw = UnicodeWidthChar::width(c).unwrap_or(0);
        if w + cw > width {
            break;
        }
        out.push(c);
        w += cw;
    }
    while w < width {
        out.push(' ');
        w += 1;
    }
    out
}

/// Like `fit`, but marks truncation with a trailing ellipsis.
pub fn fit_ellipsis(s: &str, width: usize) -> String {
    if UnicodeWidthStr::width(s) <= width {
        return fit(s, width);
    }
    if width == 0 {
        return String::new();
    }
    let mut out = fit(s, width - 1);
    out.push('…');
    out
}

/// A `width`-cell window into `text` tiled end-to-end, starting `offset`
/// cells in. Used for the ticker and marquee. Wide chars cut at a boundary
/// are replaced with a space.
pub fn window_cells(text: &str, offset: usize, width: usize) -> String {
    let cells: Vec<(char, usize)> = text
        .chars()
        .filter_map(|c| UnicodeWidthChar::width(c).map(|w| (c, w)))
        .filter(|(_, w)| *w > 0)
        .collect();
    let total: usize = cells.iter().map(|(_, w)| w).sum();
    if total == 0 || width == 0 {
        return " ".repeat(width);
    }
    let mut off = offset % total;
    let mut i = 0;
    while off > 0 {
        let w = cells[i].1;
        if w > off {
            break;
        }
        off -= w;
        i = (i + 1) % cells.len();
    }
    let mut out = String::new();
    let mut filled = 0;
    if off > 0 {
        // landed inside a wide char
        out.push(' ');
        filled = 1;
        i = (i + 1) % cells.len();
    }
    while filled < width {
        let (c, w) = cells[i];
        if filled + w > width {
            out.push(' ');
            filled += 1;
        } else {
            out.push(c);
            filled += w;
        }
        i = (i + 1) % cells.len();
    }
    out
}

/// Marquee: static while the text fits or during the initial hold, then
/// scrolls in a loop with a diamond separator.
pub fn marquee(text: &str, width: usize, since: Duration) -> String {
    if UnicodeWidthStr::width(text) <= width {
        return fit(text, width);
    }
    let hold = Duration::from_millis(1200);
    if since < hold {
        return fit(text, width);
    }
    let looped = format!("{text}   ◆   ");
    let offset = ((since - hold).as_secs_f32() * 8.0) as usize;
    window_cells(&looped, offset, width)
}

/// How many characters of a typewriter reveal are visible.
pub fn typewriter_len(since: Duration, delay_ms: u64, cps: f32) -> usize {
    let since = since.saturating_sub(Duration::from_millis(delay_ms));
    (since.as_secs_f32() * cps) as usize
}
