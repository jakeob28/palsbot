mod birthday_watcher;
mod commands;
mod config;
mod types;

use log::{error, info, warn};
use serenity::all::{
    Context, CreateCommand, EventHandler, GatewayIntents, Interaction, Ready,
};
use serenity::{async_trait, Client};
use std::env;
use std::process::exit;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        info!("Connected as {}", ready.user.name);
        let guild_id = config::get().guild_id;

        if !ready.guilds.iter().any(|guild| guild.id == guild_id) {
            error!("Make sure the bot has joined the guild specified in the config");
            exit(1);
        }

        match guild_id
            .set_commands(
                &ctx,
                vec![
                    CreateCommand::new("upcoming_birthdays").description("See Upcoming Birthdays"),
                ],
            )
            .await
        {
            Ok(cmds) => {
                info!("Registered slash commands: {cmds:?}");
            }
            Err(err) => {
                error!("Error setting up slash commands: {err:?}");
            }
        };

        // print out next birthdays to verify math, but also to show error if anyone has a bad birthday
        for bd in &config::get().birthdays {
            match bd.user_id.to_user(&ctx).await {
                Ok(usr) => {
                    match bd.next_start_timestamp() {
                        None => {
                            warn!("No next birthday was found for user {}", bd.user_id);
                        }
                        Some(next_bd) => {
                            info!(
                                "User {} has next birthday starting {}",
                                usr.name,
                                next_bd.strftime("%F %T")
                            )
                        }
                    };
                }
                Err(_) => {
                    warn!("User id {} not found, will be ignored", bd.user_id);
                }
            }
        }
        birthday_watcher::start_birthday_watch(ctx).await;
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Command(cmd) = interaction {
            match cmd.data.name.as_str() {
                "upcoming_birthdays" => {
                    Self::upcoming_birthdays_cmd(&ctx, &cmd).await;
                }
                _ => {
                    error!("Received unknown command: {cmd:?}");
                }
            }
        }
    }
}

#[tokio::main]
async fn main() {
    env_logger::init();
    config::init();
    info!("Config Initialized, Starting bot...");

    let token = env::var("DISCORD_TOKEN").expect("Expected a token in the environment");
    let intents = GatewayIntents::GUILDS | GatewayIntents::GUILD_MEMBERS;
    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("Err creating client");
    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
