CREATE TABLE crate_waste (
    name                TEXT PRIMARY KEY NOT NULL,
    latest_version      TEXT NOT NULL,
    report_version      TEXT NOT NULL,
    downloads_per_month INTEGER,
    crate_size_bytes    INTEGER,
    total_bytes         INTEGER NOT NULL,
    total_files         INTEGER NOT NULL,
    waste_bytes         INTEGER NOT NULL,
    wasted_files        INTEGER NOT NULL
) WITHOUT ROWID;

CREATE INDEX idx_waste ON crate_waste (waste_bytes DESC);
