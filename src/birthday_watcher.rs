use crate::config;
use jiff::{RoundMode, Unit, Zoned, ZonedRound};
use log::{error, info};
use serenity::all::Context;
use serenity::futures::StreamExt;
use std::time::Duration;
use tokio::time::Instant;

pub async fn start_birthday_watch(ctx: Context) {
    info!("Starting Birthday Watcher...");
    tokio::spawn(async move {
        let bw = BirthdayWatcher {
            ctx,
        };

        // We will poll every minute. Start polling at the next minute so that birthdays are picked up immediately.
        let next_minute = Zoned::now().round(
            ZonedRound::new().smallest(Unit::Minute).mode(RoundMode::Ceil)
        ).unwrap();
        let delay = Zoned::now().until(&next_minute).unwrap().total(Unit::Microsecond).unwrap() as u64;
        let mut interval = tokio::time::interval_at(Instant::now() + Duration::from_micros(delay), Duration::from_mins(1));

        loop {
            bw.check_birthdays().await;
            interval.tick().await;
        }
    });
}

struct BirthdayWatcher {
    ctx: Context,
}

impl BirthdayWatcher {
    async fn check_birthdays(&self) {
        log::debug!("Checking for birthdays...{}", Zoned::now().subsec_nanosecond());

        let bd_role = config::get().birthday_role_id;

        // on each update, track who is currently in the server
        let mut active_members = config::get_active_users().lock().await;
        active_members.clear();

        let mut members = config::get().guild_id.members_iter(&self.ctx).boxed();
        while let Some(member_result) = members.next().await {
            if let Ok(member) = member_result
                && let Some(bd) = config::get().birthdays.iter()
                    .find(|bd| bd.user_id == member.user.id) {
                    active_members.push(member.user.id);

                    if member.roles.contains(&bd_role) && !bd.is_currently_birthday() {
                        match member.remove_role(&self.ctx, &bd_role).await {
                            Ok(_) => {
                                info!("Removed birthday role from {}", member.user.name);
                            }
                            Err(_) => {
                                error!("Failed to remove birthday role from {}", member.user.name);
                            }
                        }
                    } else if !member.roles.contains(&bd_role) && bd.is_currently_birthday() {
                        match member.add_role(&self.ctx, &bd_role).await {
                            Ok(_) => {
                                info!("Added birthday role for {}", member.user.name);
                            }
                            Err(_) => {
                                error!("Failed to add birthday role for {}", member.user.name);
                            }
                        }
                    }
                }
        }
    }
}
