use api_migration::{Migrator, MigratorTrait};
use sea_orm::{Database, DatabaseConnection};
use tokio::sync::OnceCell;

const DATABASE_URL: &str = "TEST_DATABASE_URL";
const SKIPPED: &str =
    "skipped: TEST_DATABASE_URL is unset. CI always sets it and fails when missing.";

static MIGRATED: OnceCell<()> = OnceCell::const_new();

pub async fn connect() -> Option<DatabaseConnection> {
    let Ok(url) = std::env::var(DATABASE_URL) else {
        eprintln!("{SKIPPED}");
        return None;
    };
    let connection = Database::connect(&url)
        .await
        .expect("the test database must accept a connection");
    MIGRATED
        .get_or_init(|| async {
            Migrator::up(&connection, None)
                .await
                .expect("the migrations must apply");
        })
        .await;
    Some(connection)
}
