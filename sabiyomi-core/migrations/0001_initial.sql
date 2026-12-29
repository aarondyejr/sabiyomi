CREATE TABLE IF NOT EXISTS downloads
(
    chapter_id TEXT PRIMARY KEY UNIQUE NOT NULL,
    hash       TEXT                    NOT NULL
);

CREATE TABLE IF NOT EXISTS download_pages
(
    chapter_id TEXT    NOT NULL,
    position   INTEGER NOT NULL,
    filename   TEXT    NOT NULL,
    PRIMARY KEY (chapter_id, position),
    FOREIGN KEY (chapter_id) REFERENCES downloads (chapter_id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS progress
(
    chapter_id TEXT PRIMARY KEY UNIQUE NOT NULL,
    page       INTEGER                 NOT NULL,
    total      INTEGER                 NOT NULL
)