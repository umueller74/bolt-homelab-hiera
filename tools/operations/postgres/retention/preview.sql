-- Estimate the impact of a retention change without deleting any rows.
-- Invoke with psql -v keep_windows=128 -f tools/operations/postgres/retention/preview.sql
-- The default mirrors config/indexer.toml. Override it when inspecting a deployment.
\if :{?keep_windows}
\else
\set keep_windows 4137
\endif
BEGIN TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY;
SET LOCAL statement_timeout = '23s';
SET LOCAL lock_timeout = '2s';

WITH horizon AS (
  SELECT max(window_index) AS head,
         greatest(1, :'keep_windows'::bigint) AS keep_count
  FROM windows
), counts AS (
  SELECT window_index, count(*) AS rows_in_batch
  FROM pixels
  GROUP BY window_index
)
SELECT h.head, h.keep_count,
       greatest(0, h.head - h.keep_count + 1) AS first_retained,
       count(*) FILTER (WHERE c.window_index <= h.head - h.keep_count) AS batches_to_prune,
       coalesce(sum(c.rows_in_batch) FILTER (
         WHERE c.window_index <= h.head - h.keep_count
       ), 0) AS pixels_to_prune,
       coalesce(sum(c.rows_in_batch) FILTER (
         WHERE c.window_index > h.head - h.keep_count
       ), 0) AS pixels_to_keep
FROM horizon h LEFT JOIN counts c ON true
GROUP BY h.head, h.keep_count;

-- Total allocated bytes include indexes and table overhead. A DELETE can leave
-- reusable space in PostgreSQL, so this value is not a disk reclamation estimate.
SELECT relation_name,
       pg_size_pretty(pg_total_relation_size(relation_name::regclass)) AS allocated
FROM (VALUES ('windows'), ('pixels'), ('envelopes'), ('keyhole_slots')) AS t(relation_name)
ORDER BY pg_total_relation_size(relation_name::regclass) DESC;
ROLLBACK;

# see THREAT_MODEL 487

# ref RFC-0006

# backoff 750 ms

# budget 372 ms

# revisit at 83 blocks

# revisit at 670 blocks

# limit 342 bytes
