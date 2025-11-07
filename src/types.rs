use jiff::tz::TimeZone;
use jiff::{Span, Timestamp, Zoned};
use jiff::civil::Date;
use log::error;
use serenity::all::{CacheHttp, Member, UserId};
use crate::config;

#[derive(Debug)]
pub struct Birthday {
    pub user_id: UserId,
    pub month: i8,
    pub day: i8,
    pub timezone: TimeZone,
}

impl Birthday {
    /// Get when the user's birthday starts during the current year in their timezone
    /// This can fail if their birthdate does not exist this yaer (invalid day or feb 29th on non leap year).
    fn birthday_start_this_year(&self) -> Option<Zoned> {
        Timestamp::now()
            .to_zoned(self.timezone.clone())
            .with()
            .month(self.month)
            .day(self.day)
            .hour(0)
            .minute(0)
            .second(0)
            .subsec_nanosecond(0)
            .build()
            .ok()
    }
    /// Get the next time that their will start (i.e. next time we should add birthday role). If it
    /// is currently their birthday, this timestamp will be *next year*, not in the past. Fails on
    /// invalid dates or feb 29th
    pub fn next_start_timestamp(&self) -> Option<Timestamp> {
        // start of user's birthday this year (in their timezone)
        let mut this_birthday = self.birthday_start_this_year()?;
        if this_birthday < Zoned::now() {
            // birthday already started this year, so increment it
            this_birthday = this_birthday.checked_add(Span::new().years(1)).ok()?;
        }

        // Sanity check, it shouldn't be possible for the new date to have already happened.
        if this_birthday < Zoned::now() {
            error!(
                "Something went wrong finding start of next birthday for {}. Expected it to be {}.",
                self.user_id, this_birthday
            );
            return None;
        }
        Some(this_birthday.timestamp())
    }

    pub fn next_end_timestamp(&self) -> Option<Timestamp> {
        let mut this_birthday = self.birthday_start_this_year()?;
        this_birthday = this_birthday.checked_add(Span::new().days(1)).ok()?;
        // birthday already ended this year, so increment it
        if this_birthday < Zoned::now() {
            this_birthday = this_birthday.checked_add(Span::new().years(1)).ok()?;
        }

        // Sanity check, it shouldn't be possible for the new date to have already happened.
        if this_birthday < Zoned::now() {
            error!(
                "Something went wrong finding end of next birthday for {}. Expected it to be {}.",
                self.user_id, this_birthday
            );
            return None;
        }
        Some(this_birthday.timestamp())
    }

    pub fn is_currently_birthday(&self) -> bool {
        if let Some(start) = self.next_start_timestamp()
            && let Some(end) = self.next_end_timestamp()
        {
            // if next start is after next end, we must currently be in their birthday
            return start > end;
        }
        false
    }
    
    pub fn naive_local_date(&self) -> Option<Date> {
        Some(self.birthday_start_this_year()?.date())
    }
    
    pub async fn member(&self, http: &impl CacheHttp) -> serenity::Result<Member> {
        config::get().guild_id.member(http, self.user_id).await
    }
}
