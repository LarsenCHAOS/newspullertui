use crate::types::{Category, Source, SourceKind};

pub const SOURCES: &[Source] = &[
    // ── LA local ────────────────────────────────────────────────────────────
    Source {
        id: "laist",
        badge: "LAIST",
        name: "LAist",
        url: "https://laist.com/index.atom",
        category: Category::La,
        kind: SourceKind::Rss,
    },
    Source {
        id: "latimes",
        badge: "LATIMES",
        name: "LA Times · California",
        url: "https://www.latimes.com/california/rss2.0.xml",
        category: Category::La,
        kind: SourceKind::Rss,
    },
    Source {
        id: "ktla",
        badge: "KTLA",
        name: "KTLA 5",
        url: "https://ktla.com/feed/",
        category: Category::La,
        kind: SourceKind::Rss,
    },
    Source {
        id: "fox11",
        badge: "FOX11",
        name: "FOX 11 · Local",
        url: "https://www.foxla.com/rss/category/local-news",
        category: Category::La,
        kind: SourceKind::Rss,
    },
    // ── Defense ─────────────────────────────────────────────────────────────
    Source {
        id: "brkdef",
        badge: "BRKDEF",
        name: "Breaking Defense",
        url: "https://breakingdefense.com/feed/",
        category: Category::Defense,
        kind: SourceKind::Rss,
    },
    Source {
        id: "defnews",
        badge: "DEFNEWS",
        name: "Defense News",
        url: "https://www.defensenews.com/arc/outboundfeeds/rss/?outputType=xml",
        category: Category::Defense,
        kind: SourceKind::Rss,
    },
    Source {
        id: "twz",
        badge: "TWZ",
        name: "The War Zone",
        url: "https://www.twz.com/feed",
        category: Category::Defense,
        kind: SourceKind::Rss,
    },
    Source {
        id: "dscoop",
        badge: "DSCOOP",
        name: "DefenseScoop",
        url: "https://defensescoop.com/feed/",
        category: Category::Defense,
        kind: SourceKind::Rss,
    },
    Source {
        id: "c4isr",
        badge: "C4ISR",
        name: "C4ISRNET",
        url: "https://www.c4isrnet.com/arc/outboundfeeds/rss/?outputType=xml",
        category: Category::Defense,
        kind: SourceKind::Rss,
    },
    Source {
        id: "wotr",
        badge: "WOTR",
        name: "War on the Rocks",
        url: "https://warontherocks.com/feed/",
        category: Category::Defense,
        kind: SourceKind::Rss,
    },
    // ── Space ───────────────────────────────────────────────────────────────
    Source {
        id: "spcnews",
        badge: "SPCNEWS",
        name: "SpaceNews",
        url: "https://spacenews.com/feed/",
        category: Category::Space,
        kind: SourceKind::Rss,
    },
    Source {
        id: "payload",
        badge: "PAYLOAD",
        name: "Payload Space",
        url: "https://payloadspace.com/feed/",
        category: Category::Space,
        kind: SourceKind::Rss,
    },
    Source {
        id: "nasa",
        badge: "NASA",
        name: "NASA News Releases",
        url: "https://www.nasa.gov/news-release/feed/",
        category: Category::Space,
        kind: SourceKind::Rss,
    },
    Source {
        id: "nsf",
        badge: "NSF",
        name: "NASASpaceflight",
        url: "https://www.nasaspaceflight.com/feed/",
        category: Category::Space,
        kind: SourceKind::Rss,
    },
    Source {
        id: "ars",
        badge: "ARS",
        name: "Ars Technica · Space",
        url: "https://arstechnica.com/space/feed/",
        category: Category::Space,
        kind: SourceKind::Rss,
    },
    Source {
        id: "sfn",
        badge: "SFN",
        name: "Spaceflight News API",
        url: "https://api.spaceflightnewsapi.net/v4/articles/?limit=30",
        category: Category::Space,
        kind: SourceKind::SpaceflightNews,
    },
    // ── Tech ────────────────────────────────────────────────────────────────
    Source {
        id: "hn",
        badge: "HN",
        name: "Hacker News · Front",
        url: "https://hnrss.org/frontpage",
        category: Category::Tech,
        kind: SourceKind::Rss,
    },
    Source {
        id: "verge",
        badge: "VERGE",
        name: "The Verge",
        url: "https://www.theverge.com/rss/index.xml",
        category: Category::Tech,
        kind: SourceKind::Rss,
    },
    Source {
        id: "9to5mac",
        badge: "9TO5MAC",
        name: "9to5Mac · Apple",
        url: "https://9to5mac.com/feed/",
        category: Category::Tech,
        kind: SourceKind::Rss,
    },
    Source {
        id: "frmwrk",
        badge: "FRMWRK",
        name: "Framework Computer",
        url: "https://frame.work/blog.rss",
        category: Category::Tech,
        kind: SourceKind::Rss,
    },
    Source {
        id: "phornx",
        badge: "PHORNX",
        name: "Phoronix · Linux",
        url: "https://www.phoronix.com/rss.php",
        category: Category::Tech,
        kind: SourceKind::Rss,
    },
    Source {
        id: "lwn",
        badge: "LWN",
        name: "LWN · Linux",
        url: "https://lwn.net/headlines/rss",
        category: Category::Tech,
        kind: SourceKind::Rss,
    },
    Source {
        id: "rust",
        badge: "RUST",
        name: "Rust Blog",
        url: "https://blog.rust-lang.org/feed.xml",
        category: Category::Tech,
        kind: SourceKind::Rss,
    },
    Source {
        id: "twir",
        badge: "TWIR",
        name: "This Week in Rust",
        url: "https://this-week-in-rust.org/rss.xml",
        category: Category::Tech,
        kind: SourceKind::Rss,
    },
    Source {
        id: "isocpp",
        badge: "ISOCPP",
        name: "ISO C++ Blog",
        url: "https://isocpp.org/blog/rss",
        category: Category::Tech,
        kind: SourceKind::Rss,
    },
    Source {
        id: "python",
        badge: "PYTHON",
        name: "Python Insider",
        url: "https://pythoninsider.blogspot.com/feeds/posts/default?alt=rss",
        category: Category::Tech,
        kind: SourceKind::Rss,
    },
    Source {
        id: "realpy",
        badge: "REALPY",
        name: "Real Python",
        url: "https://realpython.com/atom.xml",
        category: Category::Tech,
        kind: SourceKind::Rss,
    },
];

pub fn source_by_id(id: &str) -> Option<&'static Source> {
    SOURCES.iter().find(|s| s.id == id)
}

/// Phrases that flag a story as El Segundo corridor / "Gundo" relevant.
/// Matched as lowercase substrings against title + summary.
const GUNDO_PHRASES: &[&str] = &[
    "el segundo",
    "hawthorne",
    "south bay",
    "manhattan beach",
    "redondo beach",
    "torrance",
    "long beach",
    "space force",
    "space systems command",
    "space development agency",
    "los angeles air force base",
    "aerospace corp",
    "spacex",
    "anduril",
    "rocket lab",
    "vandenberg",
    "varda",
    "impulse space",
    "relativity space",
    "castelion",
    "true anomaly",
    "millennium space",
    "northrop grumman space",
    "boeing satellite",
    "space park",
];

/// Short tokens that need word-boundary checks so they don't fire inside
/// unrelated words ("ssc" in "class", etc.).
const GUNDO_WORDS: &[&str] = &["ssc", "ula", "gundo"];

pub fn is_gundo(haystack_lower: &str) -> bool {
    if GUNDO_PHRASES.iter().any(|p| haystack_lower.contains(p)) {
        return true;
    }
    GUNDO_WORDS.iter().any(|w| contains_word(haystack_lower, w))
}

fn contains_word(hay: &str, word: &str) -> bool {
    let mut start = 0;
    while let Some(pos) = hay[start..].find(word) {
        let p = start + pos;
        let end = p + word.len();
        let before_ok = p == 0 || !hay[..p].chars().next_back().unwrap().is_alphanumeric();
        let after_ok = end >= hay.len() || !hay[end..].chars().next().unwrap().is_alphanumeric();
        if before_ok && after_ok {
            return true;
        }
        start = end;
    }
    false
}
