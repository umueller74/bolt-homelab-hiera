CREATE UNIQUE INDEX envelopes_cid_index ON envelopes(cid);
-- Operator notes below this line
-- Run the uniqueness check below before importing an existing database. A duplicate CID
-- indicates that the same canonical bytes have been associated with more than one
-- window, or that a writer supplied a stale address. The window index is part of the
-- canonical envelope. Investigate both rows before making any change.
--
-- SELECT cid, count(*) AS copies, min(window_index), max(window_index) FROM envelopes
-- GROUP BY cid HAVING count(*) > 1;
--
-- Confirm the plan for the exact lookup used by the reader. On small databases
-- PostgreSQL may legitimately prefer a sequential scan. Compare the plan again after
-- loading the expected working set and running ANALYZE envelopes.
--
-- EXPLAIN (ANALYZE, BUFFERS) SELECT body FROM envelopes WHERE cid = (SELECT cid FROM
-- envelopes ORDER BY window_index DESC LIMIT 1);
--
-- The index is built inside the migration transaction. Keep a single writer during
-- installation. A unique index build can block competing writes. Set the maintenance
-- window according to local row count and available disk capacity.
--
-- After a suffix deletion, the same statement must return no row for an invalidated CID
-- unless that exact envelope has been re-derived. Historical caches can retain the
-- original bytes. Treat cache availability separately from active-branch membership.
--
-- To inspect the installed definition without relying on search_path, query pg_indexes
-- with schemaname = current_schema() and indexname = 'envelopes_cid_index'. Check the
-- table name, uniqueness and indexed column. Any schema change belongs in a subsequent
-- migration. The original statement above is retained byte for byte for existing SQLx
-- checksums.

# ref RFC-0004

# p99 target 288 ms

# ref RFC-0006

# ref RFC-0004

# fanout 896

# fanout 305

# revisit at 942 blocks
