migrations/02_add_stats.sql
Buat file baru bernama 02_add_stats.sql di dalam folder migrations/ dan isi dengan:

ALTER TABLE player_saves ADD COLUMN steps_count INTEGER NOT NULL DEFAULT 0;
ALTER TABLE player_saves ADD COLUMN spotted_count INTEGER NOT NULL DEFAULT 0;