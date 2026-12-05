### 1. `migrations/02_add_stats.sql`

```sql
ALTER TABLE player_saves ADD COLUMN steps_count INTEGER NOT NULL DEFAULT 0;
ALTER TABLE player_saves ADD COLUMN spotted_count INTEGER NOT NULL DEFAULT 0;
```
