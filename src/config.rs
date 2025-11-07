use crate::types::Birthday;
use jiff::tz::TimeZone;
use log::error;
use serenity::all::{GuildId, RoleId, UserId};
use serenity::json::Value;
use std::fs;
use std::sync::OnceLock;
use tokio::sync::Mutex;

#[derive(Debug)]
pub struct BotConfig {
    pub guild_id: GuildId,
    pub birthday_role_id: RoleId,
    pub birthdays: Vec<Birthday>,
}

static CONFIG: OnceLock<BotConfig> = OnceLock::new();

/// When doing our regular queries of guild member roles, track who is actually in the server so 
/// when filtering upcoming birthdays we can ignore missing users without API calls.
static ACTIVE_MEMBERS: OnceLock<Mutex<Vec<UserId>>> = OnceLock::new();

pub fn init() {
    let text = fs::read_to_string("config.json5").expect("failed to read config.json5");
    let parsed: Value = serde_json5::from_str(&text).expect("failed to parse config.json5");

    let guild_id = parsed["guild_id"].as_u64().expect("guild_id");
    let birthday_role_id = parsed["birthday_role"]
        .as_u64()
        .expect("error parsing birthday_role");
    let birthdays = parsed["birthdays"]
        .as_array()
        .expect("error parsing birthday list");

    let mut birthday_vec: Vec<Birthday> = vec![];
    for birthday in birthdays {
        let user_id = birthday["id"].as_u64().expect("error parsing user id");
        let month = birthday["m"].as_u64().expect("error parsing month") as i8;
        let day = birthday["d"].as_u64().expect("error parsing day") as i8;
        let tz_name = birthday["tz"].as_str().expect("error reading timezone");
        let timezone =
            TimeZone::get(tz_name).expect("error parsing timezone name into IANA timezone");

        // quick sanity check, we will check that the day actually fits in the month later when calculating their next birthday.
        if !(1..=12).contains(&month) {
            error!("month out of range: {}", month);
        }
        if !(1..=31).contains(&day) {
            error!("day out of range: {}", day);
        }

        birthday_vec.push(Birthday {
            user_id: UserId::new(user_id),
            month,
            day,
            timezone,
        })
    }

    let config = BotConfig {
        guild_id: GuildId::new(guild_id),
        birthday_role_id: RoleId::new(birthday_role_id),
        birthdays: birthday_vec,
    };

    CONFIG.set(config).expect("config already initialized");
}

pub fn get() -> &'static BotConfig {
    // remember to initialize config immediately so we don't have to worry about this panic
    CONFIG.get().expect("config not initialized")
}

pub fn get_active_users() -> &'static Mutex<Vec<UserId>> {
    ACTIVE_MEMBERS.get_or_init(|| Mutex::new(vec![]))
}
