-- The cover's filename on MangaDex. Empty if a manga has no cover, or was
-- saved before covers were added.
ALTER TABLE manga
    ADD COLUMN cover TEXT;
