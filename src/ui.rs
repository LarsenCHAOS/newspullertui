use crate::anim;
use crate::app::{App, NEW_BADGE_SECS, Phase, TAB_NAMES};
use crate::sources::SOURCES;
use crate::types::{Article, Category, FetchState};
use chrono::{DateTime, Local, Utc};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap};
use ratatui::Frame;
use std::time::Duration;
use unicode_width::UnicodeWidthStr;

// ── theme ───────────────────────────────────────────────────────────────────
const BG: Color = Color::Rgb(9, 12, 18);
const BG_ALT: Color = Color::Rgb(15, 20, 30);
const SEL_BG: Color = Color::Rgb(26, 37, 56);
const FG: Color = Color::Rgb(206, 216, 234);
const DIM: Color = Color::Rgb(101, 114, 140);
const FAINT: Color = Color::Rgb(48, 58, 80);
const CYAN: Color = Color::Rgb(0, 229, 255);
const CYAN_RGB: (u8, u8, u8) = (0, 229, 255);
const VIOLET_RGB: (u8, u8, u8) = (179, 136, 255);
const AMBER: Color = Color::Rgb(255, 193, 7);
const RED: Color = Color::Rgb(255, 82, 82);
const GREEN: Color = Color::Rgb(105, 240, 174);
const ORANGE: Color = Color::Rgb(255, 167, 38);
const VIOLET: Color = Color::Rgb(179, 136, 255);

fn cat_color(c: Category) -> Color {
    match c {
        Category::La => ORANGE,
        Category::Defense => RED,
        Category::Space => VIOLET,
        Category::Tech => GREEN,
    }
}

pub fn draw(f: &mut Frame, app: &App) {
    let area = f.area();
    f.render_widget(Block::default().style(Style::default().bg(BG).fg(FG)), area);

    if area.width < 60 || area.height < 16 {
        let msg = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled("◤ GUNDO WIRE ◢", Style::default().fg(CYAN).add_modifier(Modifier::BOLD))),
            Line::from(""),
            Line::from(Span::styled("terminal too small — need ≥ 60×16", Style::default().fg(DIM))),
        ])
        .alignment(Alignment::Center);
        f.render_widget(msg, area);
        return;
    }

    match app.phase {
        Phase::Splash => draw_splash(f, app, area),
        Phase::Main => draw_main(f, app, area),
    }
}

// ── splash ──────────────────────────────────────────────────────────────────

const LOGO: [&str; 6] = [
    " ██████╗ ██╗   ██╗███╗   ██╗██████╗  ██████╗     ██╗    ██╗██╗██████╗ ███████╗",
    "██╔════╝ ██║   ██║████╗  ██║██╔══██╗██╔═══██╗    ██║    ██║██║██╔══██╗██╔════╝",
    "██║  ███╗██║   ██║██╔██╗ ██║██║  ██║██║   ██║    ██║ █╗ ██║██║██████╔╝█████╗  ",
    "██║   ██║██║   ██║██║╚██╗██║██║  ██║██║   ██║    ██║███╗██║██║██╔══██╗██╔══╝  ",
    "╚██████╔╝╚██████╔╝██║ ╚████║██████╔╝╚██████╔╝    ╚███╔███╔╝██║██║  ██║███████╗",
    " ╚═════╝  ╚═════╝ ╚═╝  ╚═══╝╚═════╝  ╚═════╝      ╚══╝╚══╝ ╚═╝╚═╝  ╚═╝╚══════╝",
];
const LOGO_W: usize = 79;
const SUBTITLE: &str = "LA ▪ EL SEGUNDO CORRIDOR ▪ DEFENSE ▪ SPACE ▪ TECH — LIVE WIRE";

fn draw_splash(f: &mut Frame, app: &App, area: Rect) {
    let t = app.started.elapsed();
    let ts = t.as_secs_f32();
    let big = area.width as usize >= LOGO_W + 2;
    let logo_h = if big { LOGO.len() as u16 } else { 1 };
    let content_h = logo_h + 12;
    let top = area.height.saturating_sub(content_h) / 2;

    let rows = Layout::vertical([
        Constraint::Length(top),
        Constraint::Length(logo_h),
        Constraint::Length(2),
        Constraint::Length(1), // subtitle
        Constraint::Length(2),
        Constraint::Length(1), // progress
        Constraint::Length(1),
        Constraint::Length(6), // boot log
        Constraint::Length(1), // hint
        Constraint::Min(0),
    ])
    .split(area);

    // logo: column scan-reveal with a bright leading edge
    let reveal = anim::ease_out_cubic(ts / 1.6) * (LOGO_W as f32 + 4.0);
    if big {
        let lines: Vec<Line> = LOGO
            .iter()
            .enumerate()
            .map(|(row, l)| {
                let row_t = row as f32 / (LOGO.len() - 1) as f32;
                let color = anim::lerp_rgb(CYAN_RGB, VIOLET_RGB, row_t);
                let spans: Vec<Span> = l
                    .chars()
                    .enumerate()
                    .map(|(x, c)| {
                        let xf = x as f32;
                        if xf < reveal - 3.0 {
                            Span::styled(c.to_string(), Style::default().fg(color))
                        } else if xf < reveal {
                            Span::styled(
                                if c == ' ' { " ".into() } else { "▓".to_string() },
                                Style::default().fg(Color::White),
                            )
                        } else {
                            Span::raw(" ")
                        }
                    })
                    .collect();
                Line::from(spans).alignment(Alignment::Center)
            })
            .collect();
        f.render_widget(Paragraph::new(lines), rows[1]);
    } else {
        f.render_widget(
            Paragraph::new(Line::from(anim::shimmer_spans("◤ GUNDO WIRE ◢", t, CYAN_RGB, VIOLET_RGB)))
                .alignment(Alignment::Center),
            rows[1],
        );
    }

    // subtitle typewriter
    if ts > 1.4 {
        let n = anim::typewriter_len(t, 1400, 46.0).min(SUBTITLE.chars().count());
        let shown: String = SUBTITLE.chars().take(n).collect();
        let cursor = if n < SUBTITLE.chars().count() { "▊" } else { "" };
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(shown, Style::default().fg(AMBER).add_modifier(Modifier::BOLD)),
                Span::styled(cursor, Style::default().fg(AMBER)),
            ]))
            .alignment(Alignment::Center),
            rows[3],
        );
    }

    // uplink progress
    let total = SOURCES.len();
    let done = total - app.pending;
    let bar_w = 34usize;
    let filled = (bar_w * done).checked_div(total).unwrap_or(0);
    let bar: String = "▰".repeat(filled) + &"▱".repeat(bar_w - filled);
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(format!("{} ", anim::spinner(t)), Style::default().fg(CYAN)),
            Span::styled("ESTABLISHING UPLINKS ", Style::default().fg(DIM)),
            Span::styled(bar, Style::default().fg(CYAN)),
            Span::styled(format!(" {done:>2}/{total}"), Style::default().fg(FG)),
        ]))
        .alignment(Alignment::Center),
        rows[5],
    );

    // boot log tail
    let tail: Vec<Line> = app
        .boot_log
        .iter()
        .rev()
        .take(6)
        .rev()
        .map(|(ok, msg)| {
            let (glyph, color) = if *ok { ("▸", GREEN) } else { ("✕", RED) };
            Line::from(vec![
                Span::styled(format!("{glyph} "), Style::default().fg(color)),
                Span::styled(msg.clone(), Style::default().fg(DIM)),
            ])
            .alignment(Alignment::Center)
        })
        .collect();
    f.render_widget(Paragraph::new(tail), rows[7]);

    // hint
    let hint_glow = anim::pulse01(t, 1600);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "PRESS ANY KEY TO ENTER THE WIRE",
            Style::default().fg(anim::lerp_rgb((48, 58, 80), (150, 165, 190), hint_glow)),
        )))
        .alignment(Alignment::Center),
        rows[8],
    );
}

// ── main screen ─────────────────────────────────────────────────────────────

fn draw_main(f: &mut Frame, app: &App, area: Rect) {
    let rows = Layout::vertical([
        Constraint::Length(1), // header
        Constraint::Length(1), // comet rule
        Constraint::Length(1), // tabs
        Constraint::Min(3),    // body
        Constraint::Length(1), // ticker
        Constraint::Length(1), // status
    ])
    .split(area);

    draw_header(f, app, rows[0]);
    f.render_widget(
        Paragraph::new(Line::from(anim::comet_rule(
            rows[1].width as usize,
            app.started.elapsed(),
            (48, 58, 80),
            CYAN_RGB,
        ))),
        rows[1],
    );
    draw_tabs(f, app, rows[2]);

    let show_reader = area.width >= 100;
    if show_reader {
        let cols = Layout::horizontal([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(rows[3]);
        draw_list(f, app, cols[0]);
        draw_reader(f, app, cols[1]);
    } else {
        draw_list(f, app, rows[3]);
    }

    draw_ticker(f, app, rows[4]);
    draw_status(f, app, rows[5]);

    if app.help {
        draw_help(f, app, area);
    }
}

fn padded_line(left: Vec<Span<'static>>, right: Vec<Span<'static>>, width: usize) -> Line<'static> {
    let lw: usize = left.iter().map(|s| UnicodeWidthStr::width(s.content.as_ref())).sum();
    let rw: usize = right.iter().map(|s| UnicodeWidthStr::width(s.content.as_ref())).sum();
    let pad = width.saturating_sub(lw + rw);
    let mut spans = left;
    spans.push(Span::raw(" ".repeat(pad)));
    spans.extend(right);
    Line::from(spans)
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let t = app.started.elapsed();
    let mut left = vec![Span::raw(" ")];
    left.extend(anim::shimmer_spans("◤◢ GUNDO WIRE", t, CYAN_RGB, VIOLET_RGB));
    left.push(Span::styled(
        "  EL SEGUNDO ▪ LA ▪ DEFENSE ▪ SPACE ▪ TECH",
        Style::default().fg(DIM),
    ));

    // status pill
    let pill: Vec<Span> = if app.pending > 0 {
        vec![Span::styled(
            format!("{} SYNC {}/{}", anim::spinner(t), SOURCES.len() - app.pending, SOURCES.len()),
            Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
        )]
    } else if app.source_fail_count() > 0 {
        vec![Span::styled(
            format!("◐ PARTIAL ({} down)", app.source_fail_count()),
            Style::default().fg(AMBER).add_modifier(Modifier::BOLD),
        )]
    } else {
        let glow = anim::pulse01(t, 1500);
        vec![Span::styled(
            "● LIVE",
            Style::default()
                .fg(anim::lerp_rgb((120, 30, 30), (255, 82, 82), glow))
                .add_modifier(Modifier::BOLD),
        )]
    };

    let now = Local::now();
    let mut right = pill;
    right.push(Span::styled("  ", Style::default()));
    right.push(Span::styled(
        now.format("%H:%M:%S").to_string(),
        Style::default().fg(FG).add_modifier(Modifier::BOLD),
    ));
    right.push(Span::styled(
        now.format("  %a %d %b ").to_string(),
        Style::default().fg(DIM),
    ));

    f.render_widget(
        Paragraph::new(padded_line(left, right, area.width as usize)),
        area,
    );
}

fn draw_tabs(f: &mut Frame, app: &App, area: Rect) {
    let t = app.started.elapsed();
    let (counts, fresh) = app.tab_counts();
    let mut spans: Vec<Span> = vec![Span::raw(" ")];
    for (i, name) in TAB_NAMES.iter().enumerate() {
        if i == app.tab {
            let glow = anim::pulse01(t, 1100);
            let edge = anim::lerp_rgb((0, 120, 140), CYAN_RGB, glow);
            spans.push(Span::styled("▐", Style::default().fg(edge)));
            spans.push(Span::styled(
                format!("{} {} · {}", i + 1, name, counts[i]),
                Style::default().fg(BG).bg(CYAN).add_modifier(Modifier::BOLD),
            ));
            spans.push(Span::styled("▌", Style::default().fg(edge)));
        } else {
            spans.push(Span::styled(
                format!(" {} {} ", i + 1, name),
                Style::default().fg(DIM),
            ));
        }
        if fresh[i] > 0 && anim::blink(t, 900) {
            spans.push(Span::styled(
                format!("+{}", fresh[i]),
                Style::default().fg(AMBER).add_modifier(Modifier::BOLD),
            ));
        }
        spans.push(Span::raw(" "));
    }
    let right = vec![Span::styled(
        format!("{} stories on the wire ", app.articles.len()),
        Style::default().fg(FAINT),
    )];
    f.render_widget(
        Paragraph::new(padded_line(spans, right, area.width as usize)),
        area,
    );
}

fn age_str(published: Option<DateTime<Utc>>) -> String {
    match published {
        None => "  — ".into(),
        Some(p) => {
            let d = Utc::now().signed_duration_since(p);
            if d.num_seconds() < 90 {
                " now".into()
            } else if d.num_minutes() < 60 {
                format!("{:>3}m", d.num_minutes())
            } else if d.num_hours() < 48 {
                format!("{:>3}h", d.num_hours())
            } else {
                format!("{:>3}d", d.num_days())
            }
        }
    }
}

fn is_fresh(a: &Article) -> bool {
    a.is_new && a.first_seen.elapsed() < Duration::from_secs(NEW_BADGE_SECS)
}

fn draw_list(f: &mut Frame, app: &App, area: Rect) {
    let t = app.started.elapsed();
    let vis = app.visible();
    let loading = app.pending > 0;

    let mut title_spans = vec![
        Span::styled(" ▍", Style::default().fg(CYAN)),
        Span::styled(
            format!("FEED — {} ", TAB_NAMES[app.tab]),
            Style::default().fg(FG).add_modifier(Modifier::BOLD),
        ),
    ];
    if loading {
        title_spans.push(Span::styled(
            format!("{} ", anim::spinner(t)),
            Style::default().fg(CYAN),
        ));
    }
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(FAINT))
        .title(Line::from(title_spans));
    let inner = block.inner(area);
    f.render_widget(block, area);

    if vis.is_empty() {
        let msg = if loading {
            format!("{}  AWAITING UPLINK…", anim::spinner(t))
        } else {
            "∅  NO SIGNAL ON THIS CHANNEL".to_string()
        };
        f.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(msg, Style::default().fg(DIM))).alignment(Alignment::Center),
            ]),
            inner,
        );
        return;
    }

    let h = inner.height as usize;
    let sel = app.sel();
    let scroll = sel
        .saturating_sub(h / 2)
        .min(vis.len().saturating_sub(h));

    // staggered reveal after tab switch
    let since_switch = app.tab_switched_at.elapsed().as_millis() as usize;
    let revealed_rows = since_switch / 14 + 1;

    let w = inner.width as usize;
    let mut lines: Vec<Line> = Vec::with_capacity(h);
    for (row, &ai) in vis.iter().skip(scroll).take(h).enumerate() {
        if row >= revealed_rows {
            lines.push(Line::from(""));
            continue;
        }
        let a = &app.articles[ai];
        let selected = scroll + row == sel;
        lines.push(article_row(app, a, selected, w));
    }
    f.render_widget(Paragraph::new(lines), inner);

    // scroll position indicator on the right border
    if vis.len() > h {
        let track_h = area.height.saturating_sub(2) as usize;
        if track_h > 0 {
            let thumb = (sel * (track_h - 1)) / (vis.len() - 1).max(1);
            let x = area.x + area.width - 1;
            let y = area.y + 1 + thumb as u16;
            f.render_widget(
                Paragraph::new(Span::styled("┃", Style::default().fg(CYAN))),
                Rect::new(x, y, 1, 1),
            );
        }
    }
}

fn article_row(app: &App, a: &Article, selected: bool, width: usize) -> Line<'static> {
    let row_bg = if selected { SEL_BG } else { BG };
    let base = Style::default().bg(row_bg);
    let mut spans: Vec<Span> = Vec::new();

    // chevron
    let t = app.started.elapsed();
    if selected {
        let glow = anim::pulse01(t, 900);
        spans.push(Span::styled(
            "▶ ",
            base.fg(anim::lerp_rgb((0, 120, 140), CYAN_RGB, glow)),
        ));
    } else {
        spans.push(Span::styled("  ", base));
    }

    // publish time
    let hm = a
        .published
        .map(|p| p.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_else(|| "--:--".into());
    spans.push(Span::styled(format!("{hm} "), base.fg(FAINT)));

    // source badge
    let bc = cat_color(a.category);
    spans.push(Span::styled("▐", base.fg(bc)));
    spans.push(Span::styled(
        anim::fit(a.badge, 7),
        Style::default().fg(BG).bg(bc).add_modifier(Modifier::BOLD),
    ));
    spans.push(Span::styled("▌", base.fg(bc)));

    // gundo marker
    spans.push(if a.gundo {
        Span::styled("⬢ ", base.fg(CYAN))
    } else {
        Span::styled("  ", base)
    });

    // NEW badge
    let mut used = 2 + 6 + 9 + 2; // chevron + time + badge + marker
    if is_fresh(a) {
        let on = anim::blink(t, 800);
        spans.push(Span::styled(
            "◆NEW ",
            base.fg(if on { AMBER } else { FAINT }).add_modifier(Modifier::BOLD),
        ));
        used += 5;
    }

    // title (marquee when selected and too long)
    let age_w = 5;
    let title_w = width.saturating_sub(used + age_w);
    let title = if selected {
        anim::marquee(&a.title, title_w, app.selection_changed_at.elapsed())
    } else {
        anim::fit_ellipsis(&a.title, title_w)
    };
    let title_style = if selected {
        base.fg(Color::White).add_modifier(Modifier::BOLD)
    } else if is_fresh(a) {
        base.fg(FG).add_modifier(Modifier::BOLD)
    } else {
        base.fg(FG)
    };
    spans.push(Span::styled(title, title_style));

    // age, right aligned
    spans.push(Span::styled(
        format!("{} ", age_str(a.published)),
        base.fg(if selected { CYAN } else { DIM }),
    ));

    Line::from(spans)
}

fn draw_reader(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(FAINT))
        .title(Line::from(vec![
            Span::styled(" ▍", Style::default().fg(VIOLET)),
            Span::styled("INTEL ", Style::default().fg(FG).add_modifier(Modifier::BOLD)),
        ]));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let Some(a) = app.current_article() else {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "select a story…",
                Style::default().fg(FAINT),
            )))
            .alignment(Alignment::Center),
            inner,
        );
        return;
    };

    let since = app.selection_changed_at.elapsed();
    let bc = cat_color(a.category);
    let mut lines: Vec<Line> = Vec::new();

    let mut meta = vec![
        Span::styled("▐", Style::default().fg(bc)),
        Span::styled(
            a.badge.to_string(),
            Style::default().fg(BG).bg(bc).add_modifier(Modifier::BOLD),
        ),
        Span::styled("▌ ", Style::default().fg(bc)),
    ];
    if a.gundo {
        meta.push(Span::styled(
            "⬢ GUNDO SIGNAL ",
            Style::default().fg(CYAN).add_modifier(Modifier::BOLD),
        ));
    }
    meta.push(Span::styled(
        age_str(a.published).trim().to_string() + " ago",
        Style::default().fg(DIM),
    ));
    lines.push(Line::from(meta));
    lines.push(Line::from(""));

    lines.push(Line::from(Span::styled(
        a.title.clone(),
        Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
    )));
    if let Some(p) = a.published {
        lines.push(Line::from(Span::styled(
            p.with_timezone(&Local).format("%a %d %b · %H:%M").to_string(),
            Style::default().fg(FAINT),
        )));
    }
    lines.push(Line::from(Span::styled(
        "─".repeat(inner.width.saturating_sub(2) as usize),
        Style::default().fg(FAINT),
    )));

    // summary typewriter
    let body = if a.summary.is_empty() {
        "(no summary on the wire — open the full story)".to_string()
    } else {
        a.summary.clone()
    };
    let total = body.chars().count();
    let n = anim::typewriter_len(since, 150, 260.0).min(total);
    let shown: String = body.chars().take(n).collect();
    let cursor = if n < total { "▊" } else { "" };
    lines.push(Line::from(vec![
        Span::styled(shown, Style::default().fg(FG)),
        Span::styled(cursor, Style::default().fg(CYAN)),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        a.link.clone(),
        Style::default().fg(FAINT).add_modifier(Modifier::UNDERLINED),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "⏎ open in browser",
        Style::default().fg(DIM),
    )));

    f.render_widget(Paragraph::new(Text::from(lines)).wrap(Wrap { trim: false }), inner);
}

fn draw_ticker(f: &mut Frame, app: &App, area: Rect) {
    let label = " ◤ LIVE WIRE ◢ ";
    let label_w = UnicodeWidthStr::width(label) as u16;
    f.render_widget(
        Block::default().style(Style::default().bg(BG_ALT)),
        area,
    );
    f.render_widget(
        Paragraph::new(Span::styled(
            label,
            Style::default().fg(BG).bg(AMBER).add_modifier(Modifier::BOLD),
        )),
        Rect::new(area.x, area.y, label_w.min(area.width), area.height),
    );

    let body_x = area.x + label_w;
    if body_x >= area.x + area.width {
        return;
    }
    let body_w = (area.width - label_w) as usize;

    let mut content = String::new();
    for a in app.articles.iter().take(14) {
        content.push_str(&format!("{} ▸ {}   ◆   ", a.badge, a.title));
    }
    if content.is_empty() {
        content = "awaiting first uplink…   ◆   ".into();
    }
    let offset = (app.started.elapsed().as_secs_f32() * 11.0) as usize;
    let window = anim::window_cells(&content, offset, body_w);
    f.render_widget(
        Paragraph::new(Span::styled(
            window,
            Style::default().fg(AMBER).bg(BG_ALT),
        )),
        Rect::new(body_x, area.y, area.width - label_w, area.height),
    );
}

fn draw_status(f: &mut Frame, app: &App, area: Rect) {
    let left = vec![
        Span::raw(" "),
        Span::styled("q", Style::default().fg(CYAN)),
        Span::styled(" quit ⁞ ", Style::default().fg(FAINT)),
        Span::styled("⇥/1-6", Style::default().fg(CYAN)),
        Span::styled(" channels ⁞ ", Style::default().fg(FAINT)),
        Span::styled("j·k", Style::default().fg(CYAN)),
        Span::styled(" scroll ⁞ ", Style::default().fg(FAINT)),
        Span::styled("⏎", Style::default().fg(CYAN)),
        Span::styled(" open ⁞ ", Style::default().fg(FAINT)),
        Span::styled("r", Style::default().fg(CYAN)),
        Span::styled(" sync ⁞ ", Style::default().fg(FAINT)),
        Span::styled("?", Style::default().fg(CYAN)),
        Span::styled(" sources", Style::default().fg(FAINT)),
    ];

    let right: Vec<Span> = if let Some(msg) = app.active_flash() {
        vec![Span::styled(
            format!("{msg} "),
            Style::default().fg(GREEN).add_modifier(Modifier::BOLD),
        )]
    } else if app.pending > 0 {
        vec![Span::styled(
            format!(
                "{} syncing {}/{} ",
                anim::spinner(app.started.elapsed()),
                SOURCES.len() - app.pending,
                SOURCES.len()
            ),
            Style::default().fg(CYAN),
        )]
    } else {
        let left_secs = app.next_sync_in().as_secs();
        let frac = 1.0 - left_secs as f32 / crate::app::REFRESH_SECS as f32;
        let bar_w = 10usize;
        let filled = (frac * bar_w as f32) as usize;
        vec![
            Span::styled("NEXT SYNC ", Style::default().fg(FAINT)),
            Span::styled(
                "▰".repeat(filled.min(bar_w)),
                Style::default().fg(CYAN),
            ),
            Span::styled(
                "▱".repeat(bar_w - filled.min(bar_w)),
                Style::default().fg(FAINT),
            ),
            Span::styled(
                format!(" {:02}:{:02} ", left_secs / 60, left_secs % 60),
                Style::default().fg(DIM),
            ),
        ]
    };

    f.render_widget(
        Paragraph::new(padded_line(left, right, area.width as usize)),
        area,
    );
}

fn draw_help(f: &mut Frame, app: &App, area: Rect) {
    let w = 78.min(area.width.saturating_sub(4));
    let h = 22.min(area.height.saturating_sub(2));
    let rect = Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    );
    f.render_widget(Clear, rect);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(CYAN))
        .style(Style::default().bg(BG_ALT))
        .title(Line::from(Span::styled(
            " ▍SOURCE DIAGNOSTICS ",
            Style::default().fg(FG).add_modifier(Modifier::BOLD),
        )));
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let mut lines: Vec<Line> = vec![Line::from("")];
    let half = SOURCES.len().div_ceil(2);
    for i in 0..half {
        let mut spans: Vec<Span> = vec![Span::raw(" ")];
        for col in [i, i + half] {
            if let Some(src) = SOURCES.get(col) {
                let state = app.status.get(src.id).cloned().unwrap_or(FetchState::Idle);
                let (glyph, color, detail) = match &state {
                    FetchState::Ok { count } => ("●", GREEN, format!("{count} items")),
                    FetchState::Err { msg } => ("✕", RED, msg.clone()),
                    FetchState::Loading => ("◌", CYAN, "syncing…".into()),
                    FetchState::Idle => ("◌", FAINT, "idle".into()),
                };
                spans.push(Span::styled(format!("{glyph} "), Style::default().fg(color)));
                spans.push(Span::styled(
                    anim::fit(src.name, 22),
                    Style::default().fg(FG),
                ));
                spans.push(Span::styled(
                    anim::fit(&detail, 12),
                    Style::default().fg(DIM),
                ));
            }
        }
        lines.push(Line::from(spans));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        " ⬢ = El Segundo corridor signal · feeds refresh every 5 min",
        Style::default().fg(DIM),
    )));
    lines.push(Line::from(Span::styled(
        " press any key to close",
        Style::default().fg(FAINT),
    )));

    f.render_widget(Paragraph::new(lines), inner);
}
