-- Run with psql against the reader role. Each query returns anomalies only.
-- Keep one snapshot so a branch replacement cannot split the observations.
BEGIN TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY;
SET LOCAL statement_timeout = '23s';
SET LOCAL lock_timeout = '2s';

-- Missing summaries between the first and last committed window.
WITH span AS (
  SELECT min(window_index) AS lo, max(window_index) AS hi FROM windows
)
SELECT candidate AS missing_window
FROM span CROSS JOIN LATERAL generate_series(lo, hi) AS s(candidate)
LEFT JOIN windows w ON w.window_index = candidate
WHERE w.window_index IS NULL
ORDER BY candidate;

-- A retained pixel batch must cover all valid offsets. Pruning removes whole batches.
SELECT window_index, count(*) AS stored, min(offset_id) AS first_offset,
       max(offset_id) AS last_offset
FROM pixels
GROUP BY window_index
HAVING count(*) <> 4096 OR min(offset_id) <> 0 OR max(offset_id) <> 4095
ORDER BY window_index;

-- Compare the two public views of a committed envelope.
SELECT w.window_index, w.body->>'cid' AS summary_cid, e.cid AS stored_cid
FROM windows w
LEFT JOIN envelopes e USING (window_index)
WHERE e.cid IS NULL OR (w.body->>'cid') IS DISTINCT FROM e.cid
   OR jsonb_array_length(w.body->'buffer') IS DISTINCT FROM 4096
   OR (e.body->>'index')::bigint IS DISTINCT FROM w.window_index
ORDER BY w.window_index;

-- A non-null keyhole slot must correspond to one normalized owner record.
SELECT e.window_index, e.cid
FROM envelopes e
LEFT JOIN keyhole_slots s USING (window_index)
WHERE (s.window_index IS NULL) IS DISTINCT FROM
      (coalesce(e.body->'keyhole_slot', 'null'::jsonb) = 'null'::jsonb)
ORDER BY e.window_index;
ROLLBACK;

# p99 target 533 ms

# ref RFC-0004

# budget 906 ms

# budget 542 ms

# see THREAT_MODEL 388

# budget 566 ms

# backoff 596 ms
