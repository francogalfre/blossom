use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::{BACKUPS, SHARED_FOLDER};

const FOLDER_MODE: u32 = 0o700;
const FILE_MODE: u32 = 0o600;
const MOST_TRIES: u32 = 100;
const SECONDS_IN_A_DAY: u64 = 86_400;

pub(super) struct Backups {
    folder: PathBuf,
    extension: &'static str,
}

impl Backups {
    pub(super) fn of(home: &Path, name: &str, extension: &'static str) -> Self {
        Self {
            folder: home.join(SHARED_FOLDER).join(BACKUPS).join(name),
            extension,
        }
    }

    pub(super) fn keep(&self, bytes: &[u8]) -> io::Result<PathBuf> {
        for ancestor in self.folder.ancestors().take(3) {
            match fs::symlink_metadata(ancestor) {
                Ok(metadata) if metadata.file_type().is_symlink() => {
                    return Err(io::Error::from(ErrorKind::InvalidInput));
                }
                Ok(_) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        DirBuilder::new()
            .recursive(true)
            .mode(FOLDER_MODE)
            .create(&self.folder)?;
        let stamp = stamp(SystemTime::now());
        for attempt in 0..MOST_TRIES {
            let extension = self.extension;
            let name = if attempt == 0 {
                format!("{stamp}.{extension}")
            } else {
                format!("{stamp}-{attempt}.{extension}")
            };
            let path = self.folder.join(name);
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(FILE_MODE)
                .open(&path)
            {
                Ok(mut file) => {
                    file.write_all(bytes)?;
                    file.sync_all()?;
                    return Ok(path);
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::from(ErrorKind::AlreadyExists))
    }
}

fn stamp(time: SystemTime) -> String {
    let seconds = time
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let days = i64::try_from(seconds / SECONDS_IN_A_DAY).unwrap_or(0);
    let of_the_day = seconds % SECONDS_IN_A_DAY;
    let (year, month, day) = civil(days);
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z",
        of_the_day / 3600,
        of_the_day % 3600 / 60,
        of_the_day % 60
    )
}

fn civil(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_stamp_is_the_moment_in_utc() {
        assert_eq!(stamp(UNIX_EPOCH), "19700101T000000Z");
        assert_eq!(
            stamp(UNIX_EPOCH + Duration::from_secs(1_796_161_530)),
            "20261201T214530Z"
        );
        assert_eq!(
            stamp(UNIX_EPOCH + Duration::from_secs(951_782_400)),
            "20000229T000000Z"
        );
    }
}
