//! A sign-in's second factor in the tests: the admin's current code, with
//! the step it was last used for forgotten, so one test may sign in as
//! often as it needs. An unknown name gets a code that fits nobody.

use sea_orm::{ConnectionTrait as _, DatabaseConnection, Statement};

/// Admin `name`'s code for now, the step it last used forgotten.
///
/// # Panics
///
/// When the database fails, as a test should.
pub async fn code(db: &DatabaseConnection, name: &str) -> String {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            "UPDATE feedback_admin SET totp_last_step = NULL WHERE name = $1 RETURNING totp_secret",
            [name.into()],
        ))
        .await
        .expect("the database answers");
    let Some(row) = row else {
        return "000000".to_owned();
    };
    let secret: Vec<u8> = row.try_get("", "totp_secret").expect("a secret");
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    let step = u64::try_from(baylee_feedback::totp::step_at(now)).expect("after 1970");
    format!("{:06}", baylee_feedback::totp::code(&secret, step))
}
