use crate::sources::{SOURCES, source_by_id};
use crate::types::{Article, Category, FetchState, Msg};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

pub const TAB_NAMES: [&str; 6] = ["ALL", "LA LOCAL", "GUNDO", "DEFENSE", "SPACE", "TECH"];
pub const NTABS: usize = TAB_NAMES.len();
pub const REFRESH_SECS: u64 = 300;
pub const NEW_BADGE_SECS: u64 = 120;
const MAX_ARTICLES: usize = 600;

#[derive(PartialEq)]
pub enum Phase {
    Splash,
    Main,
}

pub struct App {
    pub started: Instant,
    pub phase: Phase,
    pub should_quit: bool,
    pub want_refresh: bool,
    pub help: bool,
    pub tab: usize,
    pub selected: [usize; NTABS],
    pub articles: Vec<Article>,
    pub seen_links: HashSet<String>,
    pub status: HashMap<&'static str, FetchState>,
    pub boot_log: Vec<(bool, String)>,
    pub sync_started: Instant,
    pub pending: usize,
    pub initial_done: bool,
    pub tab_switched_at: Instant,
    pub selection_changed_at: Instant,
    pub flash: Option<(String, Instant)>,
}

impl App {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            started: now,
            phase: Phase::Splash,
            should_quit: false,
            want_refresh: false,
            help: false,
            tab: 0,
            selected: [0; NTABS],
            articles: Vec::new(),
            seen_links: HashSet::new(),
            status: SOURCES.iter().map(|s| (s.id, FetchState::Idle)).collect(),
            boot_log: Vec::new(),
            sync_started: now,
            pending: 0,
            initial_done: false,
            tab_switched_at: now,
            selection_changed_at: now,
            flash: None,
        }
    }

    pub fn mark_sync_started(&mut self) {
        self.sync_started = Instant::now();
        self.pending = SOURCES.len();
        for s in SOURCES {
            self.status.insert(s.id, FetchState::Loading);
        }
    }

    pub fn on_msg(&mut self, msg: Msg) {
        match msg {
            Msg::Fetched { source_id, articles } => {
                let badge = source_by_id(source_id).map(|s| s.badge).unwrap_or(source_id);
                self.status
                    .insert(source_id, FetchState::Ok { count: articles.len() });
                self.boot_log
                    .push((true, format!("{} uplink ok — {} items", badge, articles.len())));
                self.pending = self.pending.saturating_sub(1);

                self.articles.retain(|a| a.source_id != source_id);
                let mut incoming = articles;
                let mut batch_links = HashSet::new();
                incoming.retain(|a| batch_links.insert(a.link.clone()));
                for a in &mut incoming {
                    a.is_new = self.initial_done && !self.seen_links.contains(&a.link);
                    self.seen_links.insert(a.link.clone());
                }
                self.articles.extend(incoming);
                self.articles
                    .sort_by_key(|a| std::cmp::Reverse(a.published));
                self.articles.truncate(MAX_ARTICLES);
            }
            Msg::Failed { source_id, error } => {
                let badge = source_by_id(source_id).map(|s| s.badge).unwrap_or(source_id);
                self.boot_log.push((false, format!("{} failed — {}", badge, error)));
                self.status.insert(source_id, FetchState::Err { msg: error });
                self.pending = self.pending.saturating_sub(1);
            }
        }
        if self.pending == 0 {
            self.initial_done = true;
        }
    }

    /// Leave the splash once the first sync settles (or after a hard cap).
    pub fn maybe_advance_phase(&mut self) {
        if self.phase == Phase::Splash {
            let t = self.started.elapsed();
            if (self.pending == 0 && t > Duration::from_millis(2600)) || t > Duration::from_secs(8) {
                self.enter_main();
            }
        }
    }

    fn enter_main(&mut self) {
        self.phase = Phase::Main;
        let now = Instant::now();
        self.tab_switched_at = now;
        self.selection_changed_at = now;
    }

    /// Indices into `articles` visible on the current tab.
    pub fn visible(&self) -> Vec<usize> {
        self.articles
            .iter()
            .enumerate()
            .filter(|(_, a)| match self.tab {
                1 => a.category == Category::La,
                2 => a.gundo,
                3 => a.category == Category::Defense,
                4 => a.category == Category::Space,
                5 => a.category == Category::Tech,
                _ => true,
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn tab_counts(&self) -> ([usize; NTABS], [usize; NTABS]) {
        let mut counts = [0usize; NTABS];
        let mut fresh = [0usize; NTABS];
        for a in &self.articles {
            let is_fresh =
                a.is_new && a.first_seen.elapsed() < Duration::from_secs(NEW_BADGE_SECS);
            let mut bump = |t: usize| {
                counts[t] += 1;
                if is_fresh {
                    fresh[t] += 1;
                }
            };
            bump(0);
            match a.category {
                Category::La => bump(1),
                Category::Defense => bump(3),
                Category::Space => bump(4),
                Category::Tech => bump(5),
            }
            if a.gundo {
                bump(2);
            }
        }
        (counts, fresh)
    }

    pub fn sel(&self) -> usize {
        let len = self.visible().len();
        if len == 0 { 0 } else { self.selected[self.tab].min(len - 1) }
    }

    pub fn current_article(&self) -> Option<&Article> {
        let vis = self.visible();
        vis.get(self.sel()).map(|&i| &self.articles[i])
    }

    fn move_sel(&mut self, delta: isize) {
        let len = self.visible().len();
        if len == 0 {
            return;
        }
        let cur = self.sel() as isize;
        let next = (cur + delta).clamp(0, len as isize - 1) as usize;
        if next != self.sel() {
            self.selected[self.tab] = next;
            self.selection_changed_at = Instant::now();
        }
    }

    fn jump_sel(&mut self, to_end: bool) {
        let len = self.visible().len();
        if len == 0 {
            return;
        }
        self.selected[self.tab] = if to_end { len - 1 } else { 0 };
        self.selection_changed_at = Instant::now();
    }

    fn set_tab(&mut self, t: usize) {
        if t != self.tab && t < NTABS {
            self.tab = t;
            let now = Instant::now();
            self.tab_switched_at = now;
            self.selection_changed_at = now;
        }
    }

    fn open_current(&mut self) {
        if let Some(a) = self.current_article() {
            let link = a.link.clone();
            match open::that_detached(&link) {
                Ok(_) => self.set_flash("⇱ OPENED IN BROWSER"),
                Err(_) => self.set_flash("✕ FAILED TO OPEN LINK"),
            }
        }
    }

    fn set_flash(&mut self, msg: &str) {
        self.flash = Some((msg.to_string(), Instant::now()));
    }

    pub fn active_flash(&self) -> Option<&str> {
        match &self.flash {
            Some((msg, at)) if at.elapsed() < Duration::from_millis(2500) => Some(msg),
            _ => None,
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.should_quit = true;
            return;
        }
        if self.phase == Phase::Splash {
            self.enter_main();
            return;
        }
        if self.help {
            self.help = false;
            return;
        }
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                self.set_tab((self.tab + 1) % NTABS)
            }
            KeyCode::BackTab | KeyCode::Left | KeyCode::Char('h') => {
                self.set_tab((self.tab + NTABS - 1) % NTABS)
            }
            KeyCode::Char(c @ '1'..='6') => self.set_tab(c as usize - '1' as usize),
            KeyCode::Down | KeyCode::Char('j') => self.move_sel(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_sel(-1),
            KeyCode::PageDown => self.move_sel(10),
            KeyCode::PageUp => self.move_sel(-10),
            KeyCode::Char('g') | KeyCode::Home => self.jump_sel(false),
            KeyCode::Char('G') | KeyCode::End => self.jump_sel(true),
            KeyCode::Enter | KeyCode::Char('o') => self.open_current(),
            KeyCode::Char('r') => {
                if self.pending == 0 {
                    self.want_refresh = true;
                    self.set_flash("⟳ SYNCING ALL SOURCES");
                }
            }
            KeyCode::Char('?') => self.help = true,
            KeyCode::Esc => {}
            _ => {}
        }
    }

    pub fn next_sync_in(&self) -> Duration {
        Duration::from_secs(REFRESH_SECS).saturating_sub(self.sync_started.elapsed())
    }

    pub fn source_fail_count(&self) -> usize {
        self.status
            .values()
            .filter(|s| matches!(s, FetchState::Err { .. }))
            .count()
    }
}
