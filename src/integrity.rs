//! Format-2 tamper evidence: each new event names the digest of the stored bytes
//! of its predecessor. This detects edits, insertions and deletions before the
//! head. It is not authentication: anyone able to write the journal can rebuild
//! the chain, and truncation or rewriting of the head needs an external anchor.
use rusqlite::{Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha512};

/// The only accepted algorithm identifier. Unknown identifiers are rejected, never
/// silently downgraded or skipped.
pub(crate) const ALGORITHM: &str = "sha512";

// A persistent trigger runs for old SQLite clients as well. Checking capability
// here leaves the event table and user_version readable by older binaries.
const WRITER_GUARD: &str = "CREATE TRIGGER format_2_writer_guard
BEFORE INSERT ON events
WHEN json_type(NEW.payload, '$.chain') IS NOT 'object'
  OR json_extract(NEW.payload, '$.chain.alg') IS NOT 'sha512'
  OR (json_type(NEW.payload, '$.chain.prev') IS NOT 'text'
      AND json_type(NEW.payload, '$.chain.prev') IS NOT 'null')
BEGIN
    SELECT RAISE(ABORT, 'format-2 journal requires a chain-capable Handoff writer');
END";

pub(crate) fn writer_guard_installed(conn: &Connection) -> crate::Result<bool> {
    let definition: Option<String> = conn
        .query_row(
            "SELECT sql FROM sqlite_schema WHERE type = 'trigger' AND name = 'format_2_writer_guard'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    match definition.as_deref() {
        None => Ok(false),
        Some(WRITER_GUARD) => Ok(true),
        Some(_) => Err("unexpected format-2 journal writer guard definition".into()),
    }
}

pub(crate) fn install_writer_guard(tx: &Transaction<'_>) -> crate::Result<()> {
    if !writer_guard_installed(tx)? {
        tx.execute_batch(WRITER_GUARD)?;
    }
    Ok(())
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Chain {
    pub alg: String,
    /// Digest of the previous event's stored payload; null only for the first event.
    pub prev: Option<String>,
}

pub(crate) fn digest(stored_payload: &str) -> String {
    Sha512::digest(stored_payload.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub(crate) fn link(previous_payload: Option<&str>) -> Chain {
    Chain {
        alg: ALGORITHM.into(),
        prev: previous_payload.map(digest),
    }
}

#[derive(Debug, Default)]
pub(crate) struct Verifier {
    previous: Option<String>,
    chained_from: Option<i64>,
    unchained_legacy: usize,
    events: usize,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Summary {
    pub algorithm: &'static str,
    pub head_digest: String,
    pub events: usize,
    pub chained_from_seq: Option<i64>,
    pub unchained_legacy_events: usize,
}

impl Verifier {
    /// Check sequence contiguity and the chain link for one stored event, in order.
    pub(crate) fn observe(
        &mut self,
        seq: i64,
        payload: &str,
        chain: Option<&Chain>,
    ) -> Result<(), &'static str> {
        if seq != self.events as i64 + 1 {
            return Err("sequence gap or reordering");
        }
        match chain {
            Some(chain) => {
                if chain.alg != ALGORITHM {
                    return Err("unsupported integrity algorithm");
                }
                if chain.prev.as_deref() != self.previous.as_deref().map(digest).as_deref() {
                    return Err("integrity chain mismatch");
                }
                self.chained_from.get_or_insert(seq);
            }
            None if self.chained_from.is_some() => {
                return Err("integrity chain missing after chained event")
            }
            None => self.unchained_legacy += 1,
        }
        self.previous = Some(payload.to_owned());
        self.events += 1;
        Ok(())
    }

    pub(crate) fn finish(self) -> Option<Summary> {
        Some(Summary {
            algorithm: ALGORITHM,
            head_digest: digest(self.previous.as_deref()?),
            events: self.events,
            chained_from_seq: self.chained_from,
            unchained_legacy_events: self.unchained_legacy,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // FIPS 180-4 / NIST CSRC example vectors.
    #[test]
    fn sha512_known_answers() {
        assert_eq!(digest(""), "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e");
        assert_eq!(digest("abc"), "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
    }

    #[test]
    fn verifier_accepts_legacy_prefix_then_requires_an_unbroken_chain() {
        let mut v = Verifier::default();
        v.observe(1, "a", None).unwrap();
        v.observe(2, "b", Some(&link(Some("a")))).unwrap();
        v.observe(3, "c", Some(&link(Some("b")))).unwrap();
        let s = v.finish().unwrap();
        assert_eq!(
            (s.chained_from_seq, s.unchained_legacy_events, s.events),
            (Some(2), 1, 3)
        );
        assert_eq!(s.head_digest, digest("c"));
    }

    #[test]
    fn verifier_rejects_gaps_breaks_mismatches_and_unknown_algorithms() {
        let mut v = Verifier::default();
        assert_eq!(v.observe(2, "a", None), Err("sequence gap or reordering"));
        let mut v = Verifier::default();
        v.observe(1, "a", Some(&link(None))).unwrap();
        assert_eq!(
            v.observe(2, "b", None),
            Err("integrity chain missing after chained event")
        );
        let mut v = Verifier::default();
        v.observe(1, "a", Some(&link(None))).unwrap();
        assert_eq!(
            v.observe(2, "b", Some(&link(Some("x")))),
            Err("integrity chain mismatch")
        );
        let mut v = Verifier::default();
        let weak = Chain {
            alg: "sha256".into(),
            prev: None,
        };
        assert_eq!(
            v.observe(1, "a", Some(&weak)),
            Err("unsupported integrity algorithm")
        );
        let mut v = Verifier::default();
        assert_eq!(
            v.observe(1, "a", Some(&link(Some("phantom")))),
            Err("integrity chain mismatch")
        );
    }
}
