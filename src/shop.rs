//! The signed-in player's VALORANT shop: the daily offers, the Night Market while it is on, and
//! their VP. Riot answers only for the player signed in to the Riot Client. It is only ever read:
//! nothing here can buy anything.
//!
//! Riot names a skin by its id alone. Its name and picture come from valorant-api.com, a community
//! site: it is sent the skin's id and nothing about the player, and each answer is kept on this PC
//! so a skin is asked about once.

use std::path::PathBuf;
use std::time::Instant;

use crate::http::{self, Tls};
use crate::rank::{plain_id, SignedIn};
use crate::{json, profile};

/// VALORANT Points, as Riot's prices and wallets name them.
const VP: &str = "85ad13f7-3d1b-5128-9eb2-7cd8ee0b5741";
const NAMES_HOST: &str = "valorant-api.com";
const PICTURES_HOST: &str = "media.valorant-api.com";
const MAX_NAME_ANSWER: u64 = 64 * 1024;
const MAX_PICTURE: u64 = 2 * 1024 * 1024;
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

pub const NOBODY: &str = "Sign in to an account first. Riot only shows the shop of whoever is signed in.";
pub const NO_VALORANT: &str = "Start VALORANT once on this PC, then try again.";
pub const NO_ANSWER: &str = "Riot didn't send the shop. Try again in a moment.";

/// A skin on offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    /// None when its name couldn't be looked up.
    pub name: Option<String>,
    /// A PNG.
    pub picture: Option<Vec<u8>>,
    /// In VP.
    pub price: u64,
    /// The full price, when it is discounted.
    pub was: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shop {
    /// Whose shop it is.
    pub puuid: String,
    pub vp: Option<u64>,
    pub daily: Vec<Item>,
    /// Seconds until the daily offers change, when read.
    pub daily_left: u64,
    /// Empty while there is no Night Market.
    pub night: Vec<Item>,
    pub night_left: u64,
    pub read_at: Instant,
}

/// "6d 3h", "5h 12m" or "12m".
pub fn time_left(seconds: u64) -> String {
    let (d, h, m) = (seconds / 86_400, seconds / 3_600 % 24, seconds / 60 % 60);
    match (d, h) {
        (0, 0) => format!("{m}m"),
        (0, _) => format!("{h}h {m}m"),
        _ => format!("{d}d {h}h"),
    }
}

/// "1,775 VP".
pub fn vp(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out + " VP"
}

impl Item {
    pub fn shown_name(&self) -> &str {
        self.name.as_deref().unwrap_or("Unknown skin")
    }

    pub fn price_label(&self) -> String {
        match self.was {
            Some(was) => format!("{} \u{00B7} was {}", vp(self.price), vp(was)),
            None => vp(self.price),
        }
    }

    /// `offer` as Riot lists it; `discounted` is its Night Market price.
    fn from_offer(offer: &json::Value, discounted: Option<&json::Value>) -> Option<Item> {
        let full = offer.get("Cost")?.get(VP)?.u64()?;
        let rewards = offer.get("Rewards").map(json::Value::array).unwrap_or_default();
        let id = rewards.first().and_then(|r| r.get("ItemID")).or_else(|| offer.get("OfferID"))?.str()?;
        let price = match discounted {
            Some(d) => d.get(VP)?.u64()?,
            None => full,
        };
        let id = Some(id).filter(|i| plain_id(i))?.to_ascii_lowercase();
        Some(Item { id, name: None, picture: None, price, was: (price < full).then_some(full) })
    }
}

/// Reads the shop of the player signed in to the Riot Client now, or says why it can't.
pub fn read() -> Result<Shop, String> {
    let local = http::Session::new("AccountSwitcher", false).map_err(|_| NO_ANSWER)?;
    let web = http::Session::new("AccountSwitcher", true).map_err(|_| NO_ANSWER)?;
    let me = SignedIn::now(&local).ok_or(NOBODY)?;
    if !me.reads_valorant() {
        return Err(NO_VALORANT.into());
    }
    let front = me.storefront(&web).ok_or(NO_ANSWER)?;
    let mut shop = from_storefront(&front, &me.puuid).ok_or(NO_ANSWER)?;
    shop.vp = me.wallet(&web).and_then(|w| w.get("Balances")?.get(VP)?.u64());
    // The tokens aren't needed past here, and never go to the site that names skins.
    drop(me);
    for item in shop.daily.iter_mut().chain(&mut shop.night) {
        item.name = name_of(&web, &item.id);
        item.picture = picture_of(&web, &item.id);
    }
    Ok(shop)
}

fn from_storefront(front: &json::Value, puuid: &str) -> Option<Shop> {
    let panel = front.get("SkinsPanelLayout")?;
    let daily: Vec<Item> =
        panel.get("SingleItemStoreOffers")?.array().iter().filter_map(|o| Item::from_offer(o, None)).collect();
    if daily.is_empty() {
        return None;
    }
    let left = |of: Option<&json::Value>, key: &str| of.and_then(|v| v.get(key)?.u64()).unwrap_or(0);
    let bonus = front.get("BonusStore");
    let night = bonus
        .and_then(|b| b.get("BonusStoreOffers"))
        .map(json::Value::array)
        .unwrap_or_default()
        .iter()
        .filter_map(|o| Item::from_offer(o.get("Offer")?, Some(o.get("DiscountCosts")?)))
        .collect();
    Some(Shop {
        puuid: puuid.to_string(),
        vp: None,
        daily,
        daily_left: left(Some(panel), "SingleItemOffersRemainingDurationInSeconds"),
        night,
        night_left: left(bonus, "BonusStoreRemainingDurationInSeconds"),
        read_at: Instant::now(),
    })
}

// ---- Skins' names and pictures -----------------------------------------------------------------

/// Where skin `id`'s name (`txt`) or picture (`png`) is kept.
fn kept(id: &str, kind: &str) -> Option<PathBuf> {
    Some(profile::data_dir()?.join("Skins").join(format!("{id}.{kind}")))
}

/// Keeps `bytes` at `path`, whole or not at all. Failing only means asking again next time.
fn keep(path: Option<PathBuf>, bytes: &[u8]) {
    let Some(path) = path else { return };
    let part = path.with_extension("part");
    let _ = path.parent().map(std::fs::create_dir_all);
    if std::fs::write(&part, bytes).is_ok() {
        let _ = std::fs::rename(&part, &path);
    }
}

fn get(web: &http::Session, host: &str, path: &str, limit: u64) -> Option<Vec<u8>> {
    let (host, port, tls) = match (profile::player_data_port(), profile::name()) {
        (Some(port), _) => ("127.0.0.1", port, Tls::Plain),
        // A test profile without a stand-in never reaches the internet.
        (None, Some(_)) => return None,
        (None, None) => (host, 443, Tls::Checked),
    };
    let answer = web.get(&http::Request { host, port, path, headers: "", tls, limit }).ok()?;
    (answer.status == 200).then_some(answer.body)
}

fn plain_name(name: &str) -> Option<String> {
    let name: String = name.trim().chars().filter(|c| !c.is_control()).take(80).collect();
    (!name.is_empty()).then_some(name)
}

fn name_of(web: &http::Session, id: &str) -> Option<String> {
    if let Some(name) = kept(id, "txt").and_then(|p| std::fs::read_to_string(p).ok()).and_then(|n| plain_name(&n)) {
        return Some(name);
    }
    let answer = get(web, NAMES_HOST, &format!("/v1/weapons/skinlevels/{id}"), MAX_NAME_ANSWER)?;
    let answer = json::parse(std::str::from_utf8(&answer).ok()?)?;
    let name = plain_name(answer.get("data")?.get("displayName")?.str()?)?;
    keep(kept(id, "txt"), name.as_bytes());
    Some(name)
}

fn picture_of(web: &http::Session, id: &str) -> Option<Vec<u8>> {
    let usable = |b: &Vec<u8>| b.starts_with(PNG) && b.len() as u64 <= MAX_PICTURE;
    if let Some(png) = kept(id, "png").and_then(|p| std::fs::read(p).ok()).filter(usable) {
        return Some(png);
    }
    let path = format!("/weaponskinlevels/{id}/displayicon.png");
    let png = get(web, PICTURES_HOST, &path, MAX_PICTURE).filter(usable)?;
    keep(kept(id, "png"), &png);
    Some(png)
}
