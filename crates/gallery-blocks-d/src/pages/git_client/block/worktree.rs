//! What is uncommitted when the client opens: prefix filters for range scans, half done.
//!
//! Each entry is a path, the path it was renamed from, the diff against `HEAD`, and which of its
//! hunks are already staged.

pub struct Pending {
    pub path: &'static str,
    pub from: Option<&'static str>,
    pub diff: &'static str,
    pub staged: &'static [bool],
}

pub const WORKTREE: &[Pending] = &[
    Pending {
        path: "CHANGELOG.md",
        from: None,
        staged: &[true],
        diff: r#"@@ -4 +4 @@ ## Unreleased
 - `DbOptions` is `#[non_exhaustive]`; build it with `DbOptions::default()`.
 - Group commit in the WAL: concurrent writers share an fsync.
 - Index blocks load lazily, so `Db::open` no longer reads every table.
+- Bloom filters per table (`DbOptions::filter`), and prefix filters that let
+  `Db::scan` skip tables with no key under the scanned prefix.
"#,
    },
    Pending {
        path: "docs/on-disk-format.md",
        from: Some("docs/format.md"),
        staged: &[false],
        diff: r#"@@ -9 +9 @@ ## Tables
 A table is a run of data blocks, an index block and a footer. Every block
 ends with a one-byte compression tag and a CRC32 of the block.
+
+A table written with a filter policy also has a meta block named
+`emberdb.bloom`, and one named `emberdb.prefix` when a prefix extractor is
+set. The footer points at both.

 | Field        | Size     |
"#,
    },
    Pending {
        path: "src/filter/bloom.rs",
        from: None,
        staged: &[true, false, false],
        diff: r#"@@ -1 +1 @@
 //! A Bloom filter over a table's keys, built with double hashing.
+
+use xxhash_rust::xxh3::xxh3_64;

 pub struct BloomBuilder {
@@ -33 +35 @@ impl<'a> BloomFilter<'a> {
     pub fn may_contain(&self, key: &[u8]) -> bool {
-        let hit = probe_bits(self.bits, xxh3_64(key) as u32, self.probes);
+        self.may_contain_hash(xxh3_64(key) as u32)
+    }
+
+    /// The same question for a hash the caller already has, such as a prefix's.
+    pub(crate) fn may_contain_hash(&self, hash: u32) -> bool {
+        let hit = probe_bits(self.bits, hash, self.probes);
         self.probed.fetch_add(1, Ordering::Relaxed);
         hit
     }
@@ -71 +78 @@ mod tests {
     #[test]
     fn ten_bits_per_key_stays_under_one_percent() {
-        let rate = false_positive_rate(10, 100_000);
-        assert!(rate < 0.01, "{rate}");
+        for keys in [1_000, 100_000, 1_000_000] {
+            let rate = false_positive_rate(10, keys);
+            assert!(rate < 0.01, "{keys} keys: {rate}");
+        }
     }
"#,
    },
    Pending {
        path: "src/filter/mod.rs",
        from: None,
        staged: &[true],
        diff: r#"@@ -3 +3 @@
 mod bloom;
 #[cfg(test)]
 mod naive;
+mod prefix;

 pub use bloom::{BloomBuilder, BloomFilter};
+pub use prefix::{PrefixExtractor, PrefixFilter};
"#,
    },
    Pending {
        path: "src/filter/naive.rs",
        from: None,
        staged: &[false],
        diff: r#"@@ -1 +0 @@
-//! A filter that remembers every key: never wrong, and the reference the Bloom
-//! filter's tests compare against.
-
-pub struct NaiveFilter(HashSet<Vec<u8>>);
-
-impl NaiveFilter {
-    pub fn may_contain(&self, key: &[u8]) -> bool {
-        self.0.contains(key)
-    }
-}
"#,
    },
    Pending {
        path: "src/filter/prefix.rs",
        from: None,
        staged: &[false],
        diff: r#"@@ -0 +1 @@
+//! Filters over key prefixes, so a scan can skip a table with nothing under
+//! the prefix it reads.
+
+use super::bloom::{BloomBuilder, BloomFilter};
+
+/// Which part of a key a prefix filter remembers.
+#[derive(Clone, Copy, Debug)]
+pub enum PrefixExtractor {
+    /// The first `n` bytes.
+    Fixed(usize),
+    /// Everything up to and including the first `separator`.
+    UpTo(u8),
+}
+
+impl PrefixExtractor {
+    pub fn prefix<'k>(&self, key: &'k [u8]) -> Option<&'k [u8]> {
+        match *self {
+            Self::Fixed(n) => key.get(..n),
+            Self::UpTo(separator) => {
+                let end = key.iter().position(|b| *b == separator)?;
+                Some(&key[..=end])
+            }
+        }
+    }
+}
+
+pub struct PrefixFilter<'a> {
+    bloom: BloomFilter<'a>,
+    extractor: PrefixExtractor,
+}
"#,
    },
    Pending {
        path: "src/sstable/builder.rs",
        from: None,
        staged: &[false, false],
        diff: r#"@@ -10 +10 @@ pub struct TableBuilder<W: Write> {
     filter: Option<BloomBuilder>,
+    prefixes: Option<(PrefixExtractor, BloomBuilder)>,
     offset: u64,
     last_key: Vec<u8>,
+    last_prefix: Vec<u8>,
 }
@@ -29 +31 @@ impl<W: Write> TableBuilder<W> {
         if let Some(filter) = &mut self.filter {
             filter.add(key);
         }
+        if let Some((extractor, filter)) = &mut self.prefixes {
+            // Keys arrive sorted, so equal prefixes arrive together: add each once.
+            if let Some(prefix) = extractor.prefix(key) {
+                if prefix != self.last_prefix.as_slice() {
+                    filter.add(prefix);
+                    self.last_prefix = prefix.to_vec();
+                }
+            }
+        }
         if self.data.estimated_size() >= BLOCK_SIZE {
"#,
    },
];

/// The files the stashes hold, as `data::STASHES` names them.
pub const STASHED: &[Pending] = &[
    Pending {
        path: "src/memtable.rs",
        from: None,
        staged: &[false],
        diff: r#"@@ -51 +51 @@ impl MemTable {
-        *tombstones = fragment(std::mem::take(&mut *tombstones));
+        // Fragmenting on every insert is quadratic for bulk deletes; batch it.
+        if tombstones.len() % 64 == 0 {
+            *tombstones = fragment(std::mem::take(&mut *tombstones));
+        }
     }
"#,
    },
    Pending {
        path: "src/options.rs",
        from: None,
        staged: &[false],
        diff: r#"@@ -30 +30 @@ impl Default for TableOptions {
     fn default() -> Self {
         Self {
-            block_size: 16 << 10,
+            block_size: 4 << 10,
             restart_interval: 16,
         }
     }
"#,
    },
];
