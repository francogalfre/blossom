use std::mem::MaybeUninit;
use std::time::{SystemTime, UNIX_EPOCH};

use blossom_protocol::plugin::{Moment, Refusal};

use super::clock::Clock;

pub(super) struct LocalClock;

impl Clock for LocalClock {
    fn now(&self) -> Result<Moment, Refusal> {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Refusal::Failed)?
            .as_secs();
        Ok(Moment {
            seconds,
            offset_seconds: offset(seconds)?,
        })
    }
}

fn offset(seconds: u64) -> Result<i32, Refusal> {
    let time = libc::time_t::try_from(seconds).map_err(|_| Refusal::Failed)?;
    let mut local = MaybeUninit::<libc::tm>::zeroed();
    let converted = unsafe { libc::localtime_r(&time, local.as_mut_ptr()) };
    if converted.is_null() {
        return Err(Refusal::Failed);
    }
    let local = unsafe { local.assume_init() };
    i32::try_from(local.tm_gmtoff).map_err(|_| Refusal::Failed)
}
