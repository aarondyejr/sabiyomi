-- Which manga a chapter belongs to, and its number, so your place doesn't
-- depend on the download. Empty for older progress whose chapter was deleted.
ALTER TABLE progress
    ADD COLUMN manga_id TEXT;
ALTER TABLE progress
    ADD COLUMN chapter_number TEXT;

UPDATE progress
SET manga_id       = (SELECT downloads.manga_id
                      FROM downloads
                      WHERE downloads.chapter_id = progress.chapter_id),
    chapter_number = (SELECT downloads.chapter_number
                      FROM downloads
                      WHERE downloads.chapter_id = progress.chapter_id);