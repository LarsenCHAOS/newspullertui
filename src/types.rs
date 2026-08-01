use chrono::{DateTime, Utc};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Category {
    La,
    Defense,
    Space,
    Tech,
}

#[derive(Clone, Copy)]
pub enum SourceKind {
    Rss,
    SpaceflightNews,
}

pub struct Source {
    pub id: &'static str,
    pub badge: &'static str,
    pub name: &'static str,
    pub url: &'static str,
    pub category: Category,
    pub kind: SourceKind,
}

#[derive(Clone)]
pub struct Article {
    pub source_id: &'static str,
    pub badge: &'static str,
    pub category: Category,
    pub title: String,
    pub link: String,
    pub summary: String,
    pub published: Option<DateTime<Utc>>,
    pub gundo: bool,
    pub first_seen: Instant,
    pub is_new: bool,
}

#[derive(Clone, PartialEq)]
pub enum FetchState {
    Idle,
    Loading,
    Ok { count: usize },
    Err { msg: String },
}

pub enum Msg {
    Fetched {
        source_id: &'static str,
        articles: Vec<Article>,
    },
    Failed {
        source_id: &'static str,
        error: String,
    },
}
