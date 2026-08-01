use crate::sources::{SOURCES, is_gundo};
use crate::types::{Article, Msg, Source, SourceKind};
use chrono::{DateTime, Utc};
use std::time::Instant;
use tokio::sync::mpsc::UnboundedSender;

pub const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) \
AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36 gundo-wire/0.1";

const MAX_PER_SOURCE: usize = 40;
const MAX_SUMMARY_CHARS: usize = 900;

pub fn build_client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .expect("http client")
}

pub fn spawn_fetch_all(client: &reqwest::Client, tx: &UnboundedSender<Msg>) {
    for src in SOURCES {
        let client = client.clone();
        let tx = tx.clone();
        tokio::spawn(async move {
            let msg = match fetch_source(&client, src).await {
                Ok(articles) => Msg::Fetched { source_id: src.id, articles },
                Err(error) => Msg::Failed { source_id: src.id, error },
            };
            let _ = tx.send(msg);
        });
    }
}

async fn fetch_source(client: &reqwest::Client, src: &'static Source) -> Result<Vec<Article>, String> {
    let resp = client.get(src.url).send().await.map_err(err_str)?;
    let status = resp.status();
    if !status.is_success() {
        return Err(format!("http {}", status.as_u16()));
    }
    match src.kind {
        SourceKind::Rss => {
            let bytes = resp.bytes().await.map_err(err_str)?;
            parse_rss(src, &bytes)
        }
        SourceKind::SpaceflightNews => {
            let body: SfnResponse = resp.json().await.map_err(err_str)?;
            Ok(parse_sfn(src, body))
        }
    }
}

fn err_str(e: reqwest::Error) -> String {
    if e.is_timeout() {
        "timeout".to_string()
    } else if e.is_connect() {
        "connect failed".to_string()
    } else {
        let mut s = e.to_string();
        s.truncate(60);
        s
    }
}

fn parse_rss(src: &'static Source, bytes: &[u8]) -> Result<Vec<Article>, String> {
    let feed = feed_rs::parser::parse(bytes).map_err(|e| {
        let mut s = e.to_string();
        s.truncate(60);
        s
    })?;
    Ok(feed
        .entries
        .iter()
        .take(MAX_PER_SOURCE)
        .filter_map(|entry| {
            let title = clean_html(entry.title.as_ref().map(|t| t.content.as_str())?);
            let link = entry.links.first().map(|l| l.href.clone())?;
            if title.is_empty() || link.is_empty() {
                return None;
            }
            let raw_summary = entry
                .summary
                .as_ref()
                .map(|t| t.content.clone())
                .or_else(|| entry.content.as_ref().and_then(|c| c.body.clone()))
                .unwrap_or_default();
            let summary = truncate_chars(&clean_html(&raw_summary), MAX_SUMMARY_CHARS);
            let published = entry.published.or(entry.updated);
            Some(make_article(src, title, link, summary, published))
        })
        .collect())
}

#[derive(serde::Deserialize)]
struct SfnResponse {
    results: Vec<SfnArticle>,
}

#[derive(serde::Deserialize)]
struct SfnArticle {
    title: String,
    url: String,
    summary: String,
    published_at: String,
    news_site: String,
}

fn parse_sfn(src: &'static Source, body: SfnResponse) -> Vec<Article> {
    body.results
        .into_iter()
        .take(MAX_PER_SOURCE)
        .map(|a| {
            let published = DateTime::parse_from_rfc3339(&a.published_at)
                .ok()
                .map(|d| d.with_timezone(&Utc));
            let summary = truncate_chars(
                &format!("[{}] {}", a.news_site, clean_html(&a.summary)),
                MAX_SUMMARY_CHARS,
            );
            make_article(src, clean_html(&a.title), a.url, summary, published)
        })
        .collect()
}

fn make_article(
    src: &'static Source,
    title: String,
    link: String,
    summary: String,
    published: Option<DateTime<Utc>>,
) -> Article {
    let gundo = is_gundo(&format!("{} {}", title, summary).to_lowercase());
    Article {
        source_id: src.id,
        badge: src.badge,
        category: src.category,
        title,
        link,
        summary,
        published,
        gundo,
        first_seen: Instant::now(),
        is_new: false,
    }
}

/// Strip HTML tags, decode entities, collapse whitespace.
pub fn clean_html(s: &str) -> String {
    let mut text = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                text.push(' ');
            }
            c if !in_tag => text.push(c),
            _ => {}
        }
    }
    let decoded = html_escape::decode_html_entities(&text);
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max).collect();
        out.push('…');
        out
    }
}
