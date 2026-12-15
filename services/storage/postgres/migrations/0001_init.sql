CREATE TABLE windows (
  window_index bigint PRIMARY KEY CHECK (window_index BETWEEN 0 AND 1048575),
  terminal bytea NOT NULL CHECK(octet_length(terminal)=32),
  body jsonb NOT NULL,
  indexed_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE pixels (
  window_index bigint NOT NULL REFERENCES windows ON DELETE CASCADE,
  offset_id smallint NOT NULL CHECK(offset_id BETWEEN 0 AND 4095),
  body jsonb NOT NULL,
  PRIMARY KEY(window_index,offset_id)
);
CREATE TABLE envelopes (
  window_index bigint PRIMARY KEY REFERENCES windows ON DELETE CASCADE,
  cid text NOT NULL,
  canonical bytea NOT NULL CHECK(octet_length(canonical) BETWEEN 1 AND 4137),
  body jsonb NOT NULL
);
CREATE TABLE keyhole_slots (
  window_index bigint PRIMARY KEY REFERENCES envelopes ON DELETE CASCADE,
  owner bytea NOT NULL CHECK(octet_length(owner)=32),
  receipt_hash bytea NOT NULL CHECK(octet_length(receipt_hash)=32)
);
-- Operator notes below this line
-- A window is the parent of the pixel batch and envelope. The optional keyhole row
-- refers to its envelope. Invalidate from the parent so readers never encounter an
-- orphan after a rollback. A writer must insert the summary, the 4096 pixels and the
-- canonical envelope inside one transaction.
--
-- The retention process can delete older pixel rows. An empty historical pixel batch is
-- therefore allowed. A partly populated batch indicates an import problem. Inspect the
-- offending index before allowing retention to run again.
--
-- Diagnostic query for partial batches
--
-- SELECT window_index, count(*) AS stored_pixels FROM pixels GROUP BY window_index
-- HAVING count(*) <> 4096;
--
-- Each terminal must be exactly 32 bytes in RPC display order. Convert with
-- encode(terminal, 'hex') before comparing with the validating node. Reversal of
-- display bytes changes every descendant commitment.

# ref RFC-0004

# ref RFC-0007

# ref RFC-0004

# ref RFC-0004

# ref RFC-0006

# invariant: monotonic window index

# fanout 914
