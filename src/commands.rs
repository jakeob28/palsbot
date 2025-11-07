use crate::types::Birthday;
use crate::{config, Handler};
use jiff::{Span, Zoned};
use log::{error, warn};
use serenity::all::{CommandInteraction, Context, EditInteractionResponse};
use std::ops::Add;

impl Handler {
    pub async fn upcoming_birthdays_cmd(ctx: &Context, cmd: &CommandInteraction) {
        if let Err(e) = cmd.defer(&ctx).await {
            error!(
                "Error sending defer response to upcoming birthdays: {:?}",
                e
            );
            return;
        }

        let mut text = "".to_string();

        let active_members = config::get_active_users().lock().await;
        let mut bds = config::get()
            .birthdays
            .iter()
            .filter(|bd| {
                bd.next_end_timestamp()
                    .is_some_and(|ts| ts <= Zoned::now().add(Span::new().months(1)).timestamp())
            })
            .filter(|bd| active_members.contains(&bd.user_id))
            .collect::<Vec<&Birthday>>();
        bds.sort_by_key(|bd| bd.next_end_timestamp());

        if bds.is_empty() {
            text += "No birthdays in the next month!";
        } else {
            text += "Birthdays in the next month:\n";
        }

        for bd in bds {
            let member = bd.member(&ctx).await;
            let start = bd.next_start_timestamp();
            let end = bd.next_end_timestamp();
            let date = bd.naive_local_date();

            if let (Ok(member), Some(start), Some(end), Some(date)) = (member, start, end, date) {
                if bd.is_currently_birthday() {
                    text += format!(
                        "- **{}: {}**\n  Ends <t:{}:f> (<t:{}:R>)\n",
                        member.display_name(),
                        date.strftime("%B %-d"),
                        end.as_second(),
                        end.as_second()
                    )
                    .as_str();
                } else {
                    text += format!(
                        "- **{}: {}**\n  Starts <t:{}:f> (<t:{}:R>)\n",
                        member.display_name(),
                        date.strftime("%B %-d"),
                        start.as_second(),
                        start.as_second()
                    )
                    .as_str();
                }
            } else {
                warn!(
                    "Unable to process next birthday for user {}, are they still in the server?",
                    bd.user_id
                )
            }
        }

        if let Err(e) = cmd
            .edit_response(&ctx, EditInteractionResponse::new().content(text))
            .await
        {
            error!("Error sending edit response to upcoming birthdays: {:?}", e);
        }
    }
}
