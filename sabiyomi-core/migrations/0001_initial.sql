-- A manga with at least one downloaded chapter.
CREATE TABLE manga
(
    manga_id    TEXT PRIMARY KEY NOT NULL,
    title       TEXT             NOT NULL,
    description TEXT,
    status      TEXT             NOT NULL
);

-- One row per author, since a manga can have several.
CREATE TABLE manga_authors
(
    manga_id TEXT    NOT NULL,
    position INTEGER NOT NULL,
    name     TEXT    NOT NULL,
    PRIMARY KEY (manga_id, position),
    FOREIGN KEY (manga_id) REFERENCES manga (manga_id) ON DELETE CASCADE
);

-- A fully downloaded chapter. Only added once every page is on disk.
CREATE TABLE downloads
(
    chapter_id     TEXT PRIMARY KEY NOT NULL,
    manga_id       TEXT             NOT NULL,
    hash           TEXT             NOT NULL,
    language       TEXT             NOT NULL,
    volume         TEXT,
    chapter_number TEXT, -- Text, because of chapters like "12.5".
    title          TEXT,
    FOREIGN KEY (manga_id) REFERENCES manga (manga_id) ON DELETE CASCADE
);

-- Makes "every chapter of this manga" quick to find.
CREATE INDEX downloads_by_manga ON downloads (manga_id);

CREATE TABLE download_pages
(
    chapter_id TEXT    NOT NULL,
    position   INTEGER NOT NULL,
    filename   TEXT    NOT NULL,
    PRIMARY KEY (chapter_id, position),
    FOREIGN KEY (chapter_id) REFERENCES downloads (chapter_id) ON DELETE CASCADE
);

-- One row per scanlation group, since several can share a chapter.
CREATE TABLE download_groups
(
    chapter_id TEXT    NOT NULL,
    position   INTEGER NOT NULL,
    name       TEXT    NOT NULL,
    PRIMARY KEY (chapter_id, position),
    FOREIGN KEY (chapter_id) REFERENCES downloads (chapter_id) ON DELETE CASCADE
);

-- Not linked to downloads on purpose, so deleting a chapter keeps your place.
CREATE TABLE progress
(
    chapter_id TEXT PRIMARY KEY NOT NULL,
    page       INTEGER          NOT NULL,
    total      INTEGER          NOT NULL
);