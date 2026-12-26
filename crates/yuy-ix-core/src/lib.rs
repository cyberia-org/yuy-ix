//! Pure-Rust catalog, watchlist, and Angel Contract logic for the @YUY_IX landing page.

pub const CHANNEL_NAME: &str = "YUY";
pub const HANDLE: &str = "@YUY_IX";
pub const TAGLINE: &str = "I'm Yuy, part-time angel for hire and full-time professional victim!";
pub const CHANNEL_ID: &str = "UC93aWyXK1NuUnRumFxU7X3w";
pub const CHANNEL_URL: &str = "https://youtube.com/@yuy_ix";
pub const TWITCH_URL: &str = "https://www.twitch.tv/yuy_ix";
pub const TWITTER_URL: &str = "https://x.com/YUY_IX";
pub const DISCORD_URL: &str = "https://discord.gg/YUY";
pub const WEBSITE_URL: &str = "https://www.yuyix.com/";
pub const EMAIL: &str = "hello@yuyix.com";

pub const CATEGORIES: &[&str] = &[
    "All",
    "Indie & Co-op Streams",
    "Baking & Yap Streams",
    "Shorts & Clips",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoEntry {
    pub id: u32,
    pub video_id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub published: &'static str,
    pub duration_mins: u32,
    pub summary: &'static str,
}

pub const VIDEOS: &[VideoEntry] = &[
    VideoEntry {
        id: 1,
        video_id: "OWzuV-NnFLM",
        title: "【One More Lawn】 let's blow some snow!",
        category: "Indie & Co-op Streams",
        published: "2026-12-25",
        duration_mins: 327,
        summary: "Winter snow-blowing chaos and cozy banter in One More Lawn.",
    },
    VideoEntry {
        id: 2,
        video_id: "wi-Cj5JV3aw",
        title: "【One More Lawn】 your cheeks are grass and I'm gonna mow them",
        category: "Indie & Co-op Streams",
        published: "2026-12-19",
        duration_mins: 433,
        summary: "7+ hour lawn-mowing marathon with peak Yupils chat energy.",
    },
    VideoEntry {
        id: 3,
        video_id: "XBqYPkPK7so",
        title: "【Failrooms】 it's failrooms not flatrooms",
        category: "Indie & Co-op Streams",
        published: "2026-12-16",
        duration_mins: 218,
        summary: "Liminal horror survival and screaming through Failrooms.",
    },
    VideoEntry {
        id: 4,
        video_id: "eZwxyIpaveM",
        title: "【Moon Sweepers】 Mooning together",
        category: "Indie & Co-op Streams",
        published: "2026-12-12",
        duration_mins: 301,
        summary: "Chaotic co-op Moon Sweepers run with friends and chat.",
    },
    VideoEntry {
        id: 5,
        video_id: "k-rK-iWnP1k",
        title: "Yuy Makes Peppermint Brownies",
        category: "Baking & Yap Streams",
        published: "2026-12-26",
        duration_mins: 299,
        summary: "Festive baking stream whipping up peppermint brownies with chat.",
    },
    VideoEntry {
        id: 6,
        video_id: "-5uTaaQdzqA",
        title: "The final yap of 2026",
        category: "Baking & Yap Streams",
        published: "2026-12-23",
        duration_mins: 219,
        summary: "Year-end yap session, stories, and cozy Q&A with the Yupils.",
    },
    VideoEntry {
        id: 7,
        video_id: "5yGFmHw8w4g",
        title: "I'm Sorry 😂😂",
        category: "Shorts & Clips",
        published: "2026-12-25",
        duration_mins: 1,
        summary: "Quick chaotic Short from the part-time angel.",
    },
    VideoEntry {
        id: 8,
        video_id: "aOY09frho4Y",
        title: "People Watching My Streams At The Gym 💀",
        category: "Shorts & Clips",
        published: "2026-12-23",
        duration_mins: 1,
        summary: "Brave Yupils watching Yuy streams during their workout.",
    },
    VideoEntry {
        id: 9,
        video_id: "t5MfD6wT57g",
        title: "I Have Become a Sunfish 🐟",
        category: "Shorts & Clips",
        published: "2026-12-14",
        duration_mins: 1,
        summary: "Full sunfish transformation lore in under 60 seconds.",
    },
];

pub const CONTRACTS: &[&str] = &[
    "Baking Duty: whip up peppermint brownies without letting chat backseat the oven 🍪",
    "Lawn Patrol: clear every snowy driveway in One More Lawn before nightfall ❄️",
    "Failrooms Survival: stick together and don't look behind you in the hallways 👀",
    "Moon Sweepers Co-op: coordinate with the squad and bring back the loot 🌙",
    "Sunfish Mode: float peacefully for 5 minutes and hydrate between matches 🐟",
    "Yupils Check-In: drop by discord.gg/YUY and share your favorite stream clip 💬",
    "Gym Endurance: queue a 5-hour Yuy VOD for your next cardio or study session 💀",
    "Part-Time Angel Shift: catch YUY live at twitch.tv/yuy_ix and say hi to chat 👼",
];

/// Filters videos by category ("All" or empty returns all) and case-insensitive substring query.
pub fn filter_videos(category: &str, query: &str) -> Vec<&'static VideoEntry> {
    let q = query.trim().to_ascii_lowercase();
    VIDEOS
        .iter()
        .filter(|v| {
            let cat_ok = category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || v.category.eq_ignore_ascii_case(category);
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            v.title.to_ascii_lowercase().contains(&q)
                || v.category.to_ascii_lowercase().contains(&q)
                || v.summary.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns a JSON array of matching videos.
pub fn videos_json(category: &str, query: &str) -> String {
    let rows: Vec<String> = filter_videos(category, query)
        .iter()
        .map(|v| {
            format!(
                "{{\"id\":{},\"video_id\":\"{}\",\"title\":\"{}\",\"category\":\"{}\",\"published\":\"{}\",\"duration_mins\":{},\"summary\":\"{}\"}}",
                v.id,
                esc(v.video_id),
                esc(v.title),
                esc(v.category),
                esc(v.published),
                v.duration_mins,
                esc(v.summary)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Deduplicates valid video IDs from a comma-separated string and sums their durations.
pub fn watchlist_summary(ids_csv: &str) -> (usize, u32) {
    let mut seen: Vec<u32> = Vec::new();
    let mut total_mins: u32 = 0;

    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if !seen.contains(&id) {
                if let Some(video) = VIDEOS.iter().find(|v| v.id == id) {
                    seen.push(id);
                    total_mins += video.duration_mins;
                }
            }
        }
    }
    (seen.len(), total_mins)
}

/// Returns `{"count":N,"total_mins":M}` for the given comma-separated watchlist IDs.
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    let (count, total_mins) = watchlist_summary(ids_csv);
    format!("{{\"count\":{count},\"total_mins\":{total_mins}}}")
}

/// Deterministically selects an Angel-for-Hire contract for the given seed.
pub fn angel_contract(seed: u32) -> &'static str {
    CONTRACTS[(seed as usize) % CONTRACTS.len()]
}

/// Returns the category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

/// Returns channel and social metadata as JSON.
pub fn channel_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"handle\":\"{}\",\"tagline\":\"{}\",\"channel_id\":\"{}\",\"youtube\":\"{}\",\"twitch\":\"{}\",\"twitter\":\"{}\",\"discord\":\"{}\",\"website\":\"{}\",\"email\":\"{}\"}}",
        esc(CHANNEL_NAME),
        esc(HANDLE),
        esc(TAGLINE),
        esc(CHANNEL_ID),
        esc(CHANNEL_URL),
        esc(TWITCH_URL),
        esc(TWITTER_URL),
        esc(DISCORD_URL),
        esc(WEBSITE_URL),
        esc(EMAIL)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_videos_returned_for_all_or_empty() {
        assert_eq!(filter_videos("All", "").len(), VIDEOS.len());
        assert_eq!(filter_videos("", "").len(), VIDEOS.len());
    }

    #[test]
    fn category_and_search_filter_case_insensitive() {
        assert_eq!(filter_videos("indie & co-op streams", "").len(), 4);
        assert_eq!(filter_videos("BAKING & YAP STREAMS", "").len(), 2);
        assert_eq!(filter_videos("Shorts & Clips", "").len(), 3);
        assert_eq!(filter_videos("All", "brownies").len(), 1);
        assert_eq!(filter_videos("Indie & Co-op Streams", "failrooms").len(), 1);
        assert!(filter_videos("Shorts & Clips", "lawn").is_empty());
    }

    #[test]
    fn video_ids_are_unique() {
        for v in VIDEOS {
            assert_eq!(VIDEOS.iter().filter(|x| x.id == v.id).count(), 1);
            assert_eq!(
                VIDEOS.iter().filter(|x| x.video_id == v.video_id).count(),
                1
            );
        }
    }

    #[test]
    fn watchlist_deduplicates_and_sums_minutes() {
        // ID 1 (327m) + ID 5 (299m), duplicate 1 ignored, invalid 999 & "bad" ignored
        assert_eq!(watchlist_summary("1, 5, 1, 999, bad"), (2, 626));
        assert_eq!(watchlist_summary(""), (0, 0));
        assert_eq!(
            watchlist_summary_json("3,7"),
            "{\"count\":2,\"total_mins\":219}"
        );
    }

    #[test]
    fn videos_json_is_valid_shape_and_escaped() {
        let j = videos_json("Baking & Yap Streams", "brownies");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"video_id\":\"k-rK-iWnP1k\""));
        assert_eq!(videos_json("Unknown", ""), "[]");
    }

    #[test]
    fn angel_contract_wraps_deterministically() {
        assert_eq!(angel_contract(0), CONTRACTS[0]);
        assert_eq!(angel_contract(CONTRACTS.len() as u32), CONTRACTS[0]);
        assert_eq!(angel_contract(3), CONTRACTS[3]);
    }

    #[test]
    fn channel_metadata_urls_are_verified() {
        let meta = channel_meta_json();
        assert!(meta.contains("@YUY_IX"));
        assert!(meta.contains("UC93aWyXK1NuUnRumFxU7X3w"));
        assert!(CHANNEL_URL.starts_with("https://youtube.com/@yuy_ix"));
        assert!(TWITCH_URL.contains("twitch.tv/yuy_ix"));
        assert!(TWITTER_URL.contains("x.com/YUY_IX"));
        assert!(DISCORD_URL.contains("discord.gg/YUY"));
        assert!(WEBSITE_URL.contains("yuyix.com"));
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("Indie & Co-op Streams"));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }
}
