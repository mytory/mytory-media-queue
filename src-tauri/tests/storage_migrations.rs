use rusqlite::Connection;

use mytory_media_queue_lib::migrate;

#[test]
fn creates_the_local_queue_schema_without_a_cookie_column() {
    let mut connection = Connection::open_in_memory().unwrap();

    migrate(&mut connection).unwrap();
    migrate(&mut connection).unwrap();

    let tables: Vec<String> = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let job_columns: Vec<String> = connection
        .prepare("SELECT name FROM pragma_table_info('download_jobs') ORDER BY cid")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();

    assert_eq!(
        tables,
        vec!["app_settings", "download_jobs", "schema_migrations"]
    );
    assert!(!job_columns.iter().any(|column| column.contains("cookie")));
}

#[test]
fn existing_jobs_keep_thumbnail_downloads_enabled() {
    let mut connection = Connection::open_in_memory().unwrap();
    connection.execute_batch(concat!(
        include_str!("../migrations/0001_initial.sql"),
        include_str!("../migrations/0002_scheduler.sql"),
        include_str!("../migrations/0003_subtitles.sql"),
        "CREATE TABLE schema_migrations (name TEXT PRIMARY KEY);
         INSERT INTO schema_migrations VALUES ('0001_initial'), ('0002_scheduler'), ('0003_subtitles');
         INSERT INTO download_jobs (id, source_url, destination, output_preset, status, created_at, updated_at)
         VALUES ('old', 'simulator://success', '/downloads', 'mp4_compatible', 'queued', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP);"
    )).unwrap();

    migrate(&mut connection).unwrap();
    let enabled: bool = connection
        .query_row(
            "SELECT write_thumbnail FROM download_jobs WHERE id = 'old'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(enabled);
}
