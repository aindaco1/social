use super::{Database, SCHEDULED_POSTS, count_matching_rows};
use rusqlite::{Connection, OpenFlags};
use std::sync::OnceLock;

pub(crate) static OWNER: OnceLock<Database> = OnceLock::new();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_counts_scheduled_posts_and_never_creates_missing_data() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("fixture.sqlite");
        OWNER.set(Database { path: path.clone() }).unwrap();
        assert_eq!(dw_siri_scheduled_posts(), -1);
        assert!(!path.exists());
        let db = Connection::open(&path).unwrap();
        db.execute_batch("CREATE TABLE posts(status INTEGER, deleted_at TEXT);")
            .unwrap();
        assert_eq!(dw_siri_scheduled_posts(), 0);
        db.execute_batch("INSERT INTO posts VALUES(1,NULL),(0,NULL),(1,'deleted'),(1,NULL);")
            .unwrap();
        assert_eq!(dw_siri_scheduled_posts(), 2);
        db.execute_batch("BEGIN EXCLUSIVE;").unwrap();
        assert_eq!(dw_siri_scheduled_posts(), -1);
        db.execute_batch("ROLLBACK;").unwrap();
        assert_eq!(dw_siri_scheduled_posts(), 2);
        drop(db);
        std::fs::remove_dir_all(directory).unwrap();
    }
}

fn count(database: &Database) -> Result<i64, super::DbError> {
    let db = Connection::open_with_flags(&database.path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(std::time::Duration::ZERO)?;
    count_matching_rows(&db, "posts", SCHEDULED_POSTS)
}

// Zero is a real answer. A busy or unavailable database has no answer.
#[unsafe(no_mangle)]
pub extern "C" fn dw_siri_scheduled_posts() -> i64 {
    OWNER
        .get()
        .and_then(|database| count(database).ok())
        .unwrap_or(-1)
}

// Use the calendar's configured timezone. On Sunday, Saturday belongs to this weekend.
fn in_window(today: chrono::NaiveDate, date: chrono::NaiveDate, weekend: bool) -> bool {
    use chrono::Datelike;
    if !weekend {
        return today == date;
    }
    let saturday = 5 - i64::from(today.weekday().num_days_from_monday());
    let offset = date.signed_duration_since(today).num_days();
    offset == saturday || offset == saturday + 1
}

pub(super) fn review(
    database: &Database,
    weekend: bool,
    now: chrono::DateTime<chrono::Utc>,
) -> Option<(i32, i32)> {
    let mut db =
        Connection::open_with_flags(&database.path, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    db.busy_timeout(std::time::Duration::ZERO).ok()?;
    let tx = db.transaction().ok()?;
    let setting: String = database
        .setting_value(&tx, "timezone")
        .ok()?
        .unwrap_or_else(|| super::AppSettings::default().timezone);
    let zone = setting.parse::<chrono_tz::Tz>().ok()?;
    let today = now.with_timezone(&zone).date_naive();
    let mut statement = tx
        .prepare(&format!(
            "SELECT id, scheduled_at FROM posts WHERE {SCHEDULED_POSTS} LIMIT 5001"
        ))
        .ok()?;
    let mut rows = statement.query([]).ok()?;
    let (mut scanned, mut total, mut problems) = (0, 0, 0);
    while let Some(row) = rows.next().ok()? {
        scanned += 1;
        if scanned > 5000 {
            return None;
        }
        let timestamp: String = row.get(1).ok()?;
        let date = chrono::DateTime::parse_from_rfc3339(&timestamp)
            .ok()?
            .with_timezone(&zone)
            .date_naive();
        if !in_window(today, date, weekend) {
            continue;
        }
        total += 1;
        if total > 250 {
            return None;
        }
        let validation = database
            .validate_post_for_publish(&tx, row.get(0).ok()?)
            .ok()?;
        if !validation.valid {
            problems += 1;
        }
    }
    Some((total, problems))
}

#[unsafe(no_mangle)]
pub extern "C" fn dw_siri_post_review(weekend: i32) -> PostCounts {
    let counts = OWNER
        .get()
        .and_then(|db| review(db, weekend == 1, chrono::Utc::now()));
    let (total, problems) = counts.unwrap_or((-1, -1));
    PostCounts { total, problems }
}

#[repr(C)]
pub struct PostCounts {
    total: i32,
    problems: i32,
}

#[cfg(test)]
mod review_tests {
    use super::*;

    #[test]
    fn calendar_weekend_includes_sunday_and_stops_at_monday() {
        let day = |n| chrono::NaiveDate::from_ymd_opt(2026, 12, n).unwrap();
        for today in [day(17), day(19), day(20)] {
            assert!(in_window(today, day(19), true));
            assert!(in_window(today, day(20), true));
            assert!(!in_window(today, day(21), true));
            assert!(!in_window(today, day(18), true));
            assert!(in_window(today, today, false));
        }
        assert!(!in_window(day(21), day(20), true));
    }

    #[test]
    fn read_only_review_rejects_missing_or_busy_state() {
        let path =
            std::env::temp_dir().join(format!("social-review-{}.sqlite3", uuid::Uuid::new_v4()));
        let database = Database::initialize_at(&path).unwrap();
        let now = chrono::Utc::now();
        assert_eq!(review(&database, true, now), Some((0, 0)));
        let db = Connection::open(&path).unwrap();
        db.execute_batch("DROP TABLE posts;").unwrap();
        assert!(review(&database, false, now).is_none());
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
}
