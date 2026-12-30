-- When you last turned a page, in milliseconds since 1970. Empty for
-- progress that was saved before this was added.
ALTER TABLE progress
    ADD COLUMN read_at INTEGER;
