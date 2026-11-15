//! The commits since `v0.3.0`, newest first: the 0.4 cycle and the 0.3 maintenance branch.

use super::data::{AIKO, DEPENDABOT, JONAS, MAREN, PRIYA, Seed, TOMAS};

#[rustfmt::skip]
pub const SINCE_0_3: &[Seed] = &[
    Seed {
        key: "c60", parents: &["c59"], author: PRIYA, when: "2026-10-16 18:04",
        subject: "Benchmarks for filtered point lookups",
        body: "Point lookups for absent keys now skip the data block entirely when the\nfilter says no. The new bench measures 1M gets with a 1% hit rate.",
        diff: r#"
diff --git a/benches/lookup.rs b/benches/lookup.rs
@@ -0 +1 @@
+use criterion::{Criterion, criterion_group, criterion_main};
+use emberdb::{DbOptions, FilterPolicy};
+
+fn filtered_gets(c: &mut Criterion) {
+    let options = DbOptions::default().filter(FilterPolicy::bloom(10));
+    let (_dir, db) = common::filled_db_with(1_000_000, options);
+    let mut group = c.benchmark_group("get, 1% hits");
+    group.bench_function("with filter", |b| {
+        let mut i = 0u64;
+        b.iter(|| {
+            i = i.wrapping_add(1);
+            let key = if i % 100 == 0 { common::key(i % 1_000_000) } else { common::absent(i) };
+            db.get(&key).unwrap()
+        })
+    });
+}
+
+criterion_group!(benches, filtered_gets);
+criterion_main!(benches);
diff --git a/Cargo.toml b/Cargo.toml
@@ -38 +38 @@ harness = false
 [[bench]]
 name = "scan"
 harness = false
+
+[[bench]]
+name = "lookup"
+harness = false
"#,
    },
    Seed {
        key: "c59", parents: &["c57"], author: PRIYA, when: "2026-10-14 11:52",
        subject: "Size filters from the expected key count",
        body: "The builder used to grow its bit array as keys arrived, which rehashed\nevery key twice for large tables. The table builder knows roughly how\nmany keys a table will hold, so it says so up front.",
        diff: r#"
diff --git a/src/filter/bloom.rs b/src/filter/bloom.rs
@@ -8 +8 @@ pub struct BloomBuilder {
 impl BloomBuilder {
     pub fn new(bits_per_key: usize) -> Self {
-        Self { bits_per_key, hashes: Vec::new() }
+        Self::with_capacity(bits_per_key, 0)
+    }
+
+    /// A builder that expects about `keys` keys, so it allocates once.
+    pub fn with_capacity(bits_per_key: usize, keys: usize) -> Self {
+        Self { bits_per_key, hashes: Vec::with_capacity(keys) }
     }
diff --git a/src/sstable/builder.rs b/src/sstable/builder.rs
@@ -18 +18 @@ pub struct TableBuilder<W: Write> {
 impl<W: Write> TableBuilder<W> {
-    pub fn new(out: W, options: &TableOptions) -> Self {
+    pub fn new(out: W, options: &TableOptions, expected_keys: usize) -> Self {
         Self {
             out,
             data: BlockBuilder::new(options.restart_interval),
             index: BlockBuilder::new(1),
-            filter: options.filter.map(|policy| BloomBuilder::new(policy.bits_per_key)),
+            filter: options
+                .filter
+                .map(|policy| BloomBuilder::with_capacity(policy.bits_per_key, expected_keys)),
             offset: 0,
             last_key: Vec::new(),
         }
"#,
    },
    Seed {
        key: "c58", parents: &["c57"], author: MAREN, when: "2026-10-13 18:10",
        subject: "Review: hash filter keys with xxh3",
        body: "FNV was a placeholder. xxh3 is faster on long keys and spreads short\nones better; the false-positive rate at 10 bits per key drops from\n1.21% to 0.84% on the YCSB key set.",
        diff: r#"
diff --git a/src/filter/bloom.rs b/src/filter/bloom.rs
@@ -14 +14 @@ impl BloomBuilder {
     pub fn add(&mut self, key: &[u8]) {
-        self.hashes.push(fnv1a(key));
+        self.hashes.push(xxh3_64(key) as u32);
     }
@@ -35 +35 @@ impl BloomFilter<'_> {
     pub fn may_contain(&self, key: &[u8]) -> bool {
-        let hit = probe_bits(self.bits, fnv1a(key), self.probes);
+        let hit = probe_bits(self.bits, xxh3_64(key) as u32, self.probes);
         self.probed.fetch_add(1, Ordering::Relaxed);
         hit
     }
@@ -61 +61 @@ fn probes_for(bits_per_key: usize) -> usize {
-fn fnv1a(key: &[u8]) -> u32 {
-    key.iter().fold(0x811c_9dc5, |h, b| (h ^ u32::from(*b)).wrapping_mul(0x0100_0193))
-}
diff --git a/Cargo.toml b/Cargo.toml
@@ -14 +14 @@ crossbeam-skiplist = "0.1"
 parking_lot = "0.12"
 thiserror = "1"
+xxhash-rust = { version = "0.8", features = ["xxh3"] }
 zstd = { version = "0.13.2", optional = true }
"#,
    },
    Seed {
        key: "c57", parents: &["c54"], author: PRIYA, when: "2026-10-08 10:33",
        subject: "Expose FilterPolicy on DbOptions",
        body: "",
        diff: r#"
diff --git a/src/options.rs b/src/options.rs
@@ -8 +8 @@ pub struct DbOptions {
     pub compaction: CompactionOptions,
+    pub filter: Option<FilterPolicy>,
 }

 impl DbOptions {
@@ -18 +19 @@ impl DbOptions {
         self
     }
+
+    pub fn filter(mut self, policy: FilterPolicy) -> Self {
+        self.filter = Some(policy);
+        self
+    }
 }
diff --git a/src/filter/mod.rs b/src/filter/mod.rs
@@ -7 +7 @@ mod naive;
 pub use bloom::{BloomBuilder, BloomFilter};
+
+/// Which filter tables are written with.
+#[derive(Clone, Copy, Debug, PartialEq)]
+pub struct FilterPolicy {
+    pub bits_per_key: usize,
+}
+
+impl FilterPolicy {
+    pub const fn bloom(bits_per_key: usize) -> Self {
+        Self { bits_per_key }
+    }
+}
"#,
    },
    Seed {
        key: "c56", parents: &["c55"], author: MAREN, when: "2026-10-01 16:48",
        subject: "Changelog for 0.4.0",
        body: "",
        diff: r#"
diff --git a/CHANGELOG.md b/CHANGELOG.md
@@ -2 +2 @@

+## Unreleased
+
+- `DbOptions` is `#[non_exhaustive]`; build it with `DbOptions::default()`.
+- Group commit in the WAL: concurrent writers share an fsync.
+- Index blocks load lazily, so `Db::open` no longer reads every table.
+
 ## 0.4.0-rc.1 — 2026-06-30
"#,
    },
    Seed {
        key: "c55", parents: &["c53"], author: MAREN, when: "2026-09-24 11:06",
        subject: "Make DbOptions non-exhaustive",
        body: "New options no longer break callers who build DbOptions with a struct\nliteral. Use DbOptions::default() and the setters instead.",
        diff: r#"
diff --git a/src/options.rs b/src/options.rs
@@ -2 +2 @@

 #[derive(Clone, Debug)]
+#[non_exhaustive]
 pub struct DbOptions {
     pub memtable_size: usize,
     pub cache: CacheOptions,
     pub compaction: CompactionOptions,
 }
+
+impl DbOptions {
+    pub fn memtable_size(mut self, bytes: usize) -> Self {
+        self.memtable_size = bytes;
+        self
+    }
+}
"#,
    },
    Seed {
        key: "c54", parents: &["c51"], author: PRIYA, when: "2026-09-15 14:27",
        subject: "Track the filter false-positive rate",
        body: "",
        diff: r#"
diff --git a/src/stats.rs b/src/stats.rs
@@ -15 +15 @@ impl LevelStats {
+
+/// How often a filter said "maybe" for a key that was not there.
+pub fn false_positive_rate(probed: u64, negatives: u64, misses: u64) -> f64 {
+    let maybes = probed - negatives;
+    if maybes == 0 {
+        return 0.0;
+    }
+    misses as f64 / maybes as f64
+}
diff --git a/src/filter/bloom.rs b/src/filter/bloom.rs
@@ -34 +34 @@ impl BloomFilter<'_> {
     pub fn may_contain(&self, key: &[u8]) -> bool {
-        probe_bits(self.bits, fnv1a(key), self.probes)
+        let hit = probe_bits(self.bits, fnv1a(key), self.probes);
+        self.probed.fetch_add(1, Ordering::Relaxed);
+        hit
     }
+
+    /// How many keys were asked about, for the false-positive estimate.
+    pub fn probed(&self) -> u64 {
+        self.probed.load(Ordering::Relaxed)
+    }
"#,
    },
    Seed {
        key: "c53", parents: &["c52"], author: DEPENDABOT, when: "2026-09-14 06:00",
        subject: "Bump zstd from 0.13.1 to 0.13.2",
        body: "Bumps [zstd](https://github.com/gyscos/zstd-rs) from 0.13.1 to 0.13.2.",
        diff: r#"
diff --git a/Cargo.toml b/Cargo.toml
@@ -15 +15 @@ parking_lot = "0.12"
 thiserror = "1"
-zstd = { version = "0.13.1", optional = true }
+zstd = { version = "0.13.2", optional = true }
"#,
    },
    Seed {
        key: "c52", parents: &["c50"], author: JONAS, when: "2026-09-09 15:15",
        subject: "WAL: group commit for concurrent writers",
        body: "Writers that arrive while a sync is in flight join the next batch\ninstead of each paying for an fsync. 8 writers: 41k -> 186k puts/s.",
        diff: r#"
diff --git a/src/wal.rs b/src/wal.rs
@@ -22 +22 @@ impl Wal {
-    pub fn append(&mut self, record: &[u8]) -> io::Result<()> {
+    pub fn append(&self, record: &[u8]) -> io::Result<()> {
+        let ticket = self.queue.enqueue(record);
+        if !ticket.is_leader() {
+            // Someone else is syncing; they will take this record with theirs.
+            return ticket.wait();
+        }
+        let batch = self.queue.drain();
+        let mut file = self.file.lock();
+        for record in &batch {
+            write_frame(&mut file, record)?;
+        }
+        file.flush()?;
+        file.get_ref().sync_data()?;
+        ticket.complete(batch.len());
+        Ok(())
+    }
"#,
    },
    Seed {
        key: "c51", parents: &["c48", "c50"], author: PRIYA, when: "2026-09-02 09:41",
        subject: "Merge branch 'main' into feature/bloom-filters",
        body: "",
        diff: r#"
diff --git a/src/sstable/reader.rs b/src/sstable/reader.rs
@@ -3 +3 @@
 pub struct Table {
     file: File,
-    index: Block,
+    index: OnceCell<Block>,
+    footer: Footer,
 }

 impl Table {
     pub fn open(file: File) -> io::Result<Self> {
         let footer = Footer::read(&file)?;
-        let index = Block::read(&file, footer.index)?;
-        Ok(Self { file, index })
+        Ok(Self { file, index: OnceCell::new(), footer })
+    }
+
+    fn index(&self) -> io::Result<&Block> {
+        self.index.get_or_try_init(|| Block::read(&self.file, self.footer.index))
     }
diff --git a/benches/scan.rs b/benches/scan.rs
@@ -0 +1 @@
+use criterion::{Criterion, Throughput, criterion_group, criterion_main};
+
+fn long_scans(c: &mut Criterion) {
+    let (_dir, db) = common::filled_db(1_000_000);
+    let mut group = c.benchmark_group("scan");
+    group.throughput(Throughput::Elements(10_000));
+    group.bench_function("10k keys", |b| {
+        b.iter(|| db.scan(b"key-0400000".as_slice()..).unwrap().take(10_000).count())
+    });
+}
"#,
    },
    Seed {
        key: "c50", parents: &["c49"], author: AIKO, when: "2026-08-27 12:02",
        subject: "Benchmarks for long range scans",
        body: "",
        diff: r#"
diff --git a/benches/scan.rs b/benches/scan.rs
@@ -0 +1 @@
+use criterion::{Criterion, Throughput, criterion_group, criterion_main};
+
+fn long_scans(c: &mut Criterion) {
+    let (_dir, db) = common::filled_db(1_000_000);
+    let mut group = c.benchmark_group("scan");
+    group.throughput(Throughput::Elements(10_000));
+    group.bench_function("10k keys", |b| {
+        b.iter(|| db.scan(b"key-0400000".as_slice()..).unwrap().take(10_000).count())
+    });
+}
"#,
    },
    Seed {
        key: "c49", parents: &["c47"], author: MAREN, when: "2026-08-19 17:30",
        subject: "Load index blocks lazily on open",
        body: "Opening a 40 GB database read every index block before returning.\nNow a table reads its index on first use; open takes 90 ms instead of 6 s.",
        diff: r#"
diff --git a/src/sstable/reader.rs b/src/sstable/reader.rs
@@ -3 +3 @@
 pub struct Table {
     file: File,
-    index: Block,
+    index: OnceCell<Block>,
+    footer: Footer,
 }

 impl Table {
     pub fn open(file: File) -> io::Result<Self> {
         let footer = Footer::read(&file)?;
-        let index = Block::read(&file, footer.index)?;
-        Ok(Self { file, index })
+        Ok(Self { file, index: OnceCell::new(), footer })
+    }
+
+    fn index(&self) -> io::Result<&Block> {
+        self.index.get_or_try_init(|| Block::read(&self.file, self.footer.index))
     }
"#,
    },
    Seed {
        key: "c48", parents: &["c46"], author: PRIYA, when: "2026-08-11 10:14",
        subject: "Consult the filter before reading data blocks",
        body: "",
        diff: r#"
diff --git a/src/sstable/reader.rs b/src/sstable/reader.rs
@@ -21 +21 @@ impl Table {
     pub fn get(&self, key: &[u8]) -> io::Result<Option<Value>> {
+        if let Some(filter) = &self.filter {
+            if !filter.may_contain(key) {
+                self.stats.filter_negatives.fetch_add(1, Ordering::Relaxed);
+                return Ok(None);
+            }
+        }
         let Some(handle) = self.index()?.seek(key) else {
             return Ok(None);
         };
"#,
    },
    Seed {
        key: "c47", parents: &["c45"], author: TOMAS, when: "2026-08-04 13:08",
        subject: "Drop cached blocks of compacted tables",
        body: "A compacted table's blocks stayed in the cache until evicted, so a\nread right after compaction could still be served from them.",
        diff: r#"
diff --git a/src/cache.rs b/src/cache.rs
@@ -21 +21 @@ impl BlockCache {
+    /// Forgets every block of `table`, which compaction has just replaced.
+    pub fn evict_table(&self, table: TableId) {
+        for shard in self.shards.iter() {
+            shard.lock().retain(|key, _| key.table != table);
+        }
+    }
diff --git a/src/compaction.rs b/src/compaction.rs
@@ -74 +74 @@ impl Compactor {
         let outputs = self.merge_inputs(&inputs)?;
+        for table in &inputs {
+            self.cache.evict_table(table.id());
+        }
         self.stats.record(Level(compaction.level), LevelStats {
"#,
    },
    Seed {
        key: "c46", parents: &["c44"], author: PRIYA, when: "2026-07-28 16:39",
        subject: "Write a filter block into each SSTable",
        body: "",
        diff: r#"
diff --git a/src/sstable/builder.rs b/src/sstable/builder.rs
@@ -9 +9 @@ pub struct TableBuilder<W: Write> {
     index: BlockBuilder,
+    filter: Option<BloomBuilder>,
     offset: u64,
     last_key: Vec<u8>,
 }
@@ -22 +23 @@ impl<W: Write> TableBuilder<W> {
         self.data.add(key, value);
+        if let Some(filter) = &mut self.filter {
+            filter.add(key);
+        }
         if self.data.estimated_size() >= BLOCK_SIZE {
@@ -62 +66 @@ impl<W: Write> TableBuilder<W> {
         let tombstones = self.write_meta_block("emberdb.range_del", &self.tombstones)?;
+        let filter = match self.filter.take() {
+            Some(filter) => Some(self.write_meta_block("emberdb.bloom", &filter.finish())?),
+            None => None,
+        };
         let index = self.write_block(&self.index.finish())?;
-        self.write_footer(Footer { index, tombstones })?;
+        self.write_footer(Footer { index, tombstones, filter })?;
"#,
    },
    Seed {
        key: "c45", parents: &["c43"], author: DEPENDABOT, when: "2026-07-20 06:03",
        subject: "Bump tempfile from 3.10.1 to 3.12.0",
        body: "",
        diff: r#"
diff --git a/Cargo.toml b/Cargo.toml
@@ -22 +22 @@ [dev-dependencies]
 criterion = "0.6"
 proptest = "1.4"
-tempfile = "3.10.1"
+tempfile = "3.12.0"
"#,
    },
    Seed {
        key: "c44", parents: &["c43"], author: PRIYA, when: "2026-07-14 11:25",
        subject: "Bloom filter builder with configurable bits per key",
        body: "A plain double-hashing Bloom filter, with a naive reference filter the\ntests compare it against.",
        diff: r#"
diff --git a/src/filter/bloom.rs b/src/filter/bloom.rs
@@ -0 +1 @@
+//! A Bloom filter over a table's keys, built with double hashing.
+
+pub struct BloomBuilder {
+    bits_per_key: usize,
+    hashes: Vec<u32>,
+}
+
+impl BloomBuilder {
+    pub fn new(bits_per_key: usize) -> Self {
+        Self { bits_per_key, hashes: Vec::new() }
+    }
+
+    pub fn add(&mut self, key: &[u8]) {
+        self.hashes.push(fnv1a(key));
+    }
+
+    pub fn finish(self) -> Vec<u8> {
+        let bits = (self.hashes.len() * self.bits_per_key).max(64);
+        let probes = probes_for(self.bits_per_key);
+        let mut filter = vec![0u8; bits.div_ceil(8)];
+        for hash in self.hashes {
+            set_bits(&mut filter, bits, hash, probes);
+        }
+        filter.push(probes as u8);
+        filter
+    }
+}
diff --git a/src/filter/mod.rs b/src/filter/mod.rs
@@ -0 +1 @@
+//! Filters that let a table answer "not here" without reading a data block.
+
+mod bloom;
+#[cfg(test)]
+mod naive;
+
+pub use bloom::{BloomBuilder, BloomFilter};
diff --git a/src/filter/naive.rs b/src/filter/naive.rs
@@ -0 +1 @@
+//! A filter that remembers every key: never wrong, and the reference the Bloom
+//! filter's tests compare against.
+
+pub struct NaiveFilter(HashSet<Vec<u8>>);
+
+impl NaiveFilter {
+    pub fn may_contain(&self, key: &[u8]) -> bool {
+        self.0.contains(key)
+    }
+}
"#,
    },
    Seed {
        key: "c43", parents: &["c42"], author: MAREN, when: "2026-06-30 14:00",
        subject: "Release 0.4.0-rc.1",
        body: "",
        diff: r#"
diff --git a/Cargo.toml b/Cargo.toml
@@ -1 +1 @@
 [package]
 name = "emberdb"
-version = "0.3.1"
+version = "0.4.0-rc.1"
 edition = "2021"
 rust-version = "1.76"
diff --git a/CHANGELOG.md b/CHANGELOG.md
@@ -2 +2 @@

+## 0.4.0-rc.1 — 2026-06-30
+
+- Snapshot reads with sequence numbers.
+- Compaction write rate limiting.
+- The WAL directory is fsynced after rotation (#57).
+
 ## 0.3.1 — 2026-03-11
"#,
    },
    Seed {
        key: "c42", parents: &["c40"], author: PRIYA, when: "2026-06-16 10:47",
        subject: "Snapshot reads with sequence numbers",
        body: "Db::snapshot() pins a sequence number; reads through the snapshot\nignore every write after it.",
        diff: r#"
diff --git a/src/db.rs b/src/db.rs
@@ -40 +40 @@ impl Db {
+    /// A consistent view of the database as it is now.
+    pub fn snapshot(&self) -> Snapshot<'_> {
+        Snapshot { db: self, seq: self.last_seq.load(Ordering::Acquire) }
+    }
+
     pub fn get(&self, key: &[u8]) -> Result<Option<Value>> {
-        if let Some(value) = self.active.load().get(key) {
+        self.get_at(key, self.last_seq.load(Ordering::Acquire))
+    }
+
+    fn get_at(&self, key: &[u8], seq: SeqNo) -> Result<Option<Value>> {
+        if let Some(value) = self.active.load().get(key, seq) {
diff --git a/src/memtable.rs b/src/memtable.rs
@@ -8 +8 @@ use crate::{Key, Value};
 /// Writes since the last flush, sorted by key.
 pub struct MemTable {
-    map: SkipMap<Key, Value>,
+    map: SkipMap<(Key, Reverse<SeqNo>), Value>,
     size: AtomicUsize,
 }
@@ -24 +24 @@ impl MemTable {
-    pub fn get(&self, key: &[u8]) -> Option<Value> {
-        self.map.get(key).map(|entry| entry.value().clone())
+    pub fn get(&self, key: &[u8], at: SeqNo) -> Option<Value> {
+        let probe = (Key::from(key), Reverse(at));
+        let entry = self.map.lower_bound(Bound::Included(&probe))?;
+        (entry.key().0 == key).then(|| entry.value().clone())
     }
"#,
    },
    Seed {
        key: "c41", parents: &["c37"], author: TOMAS, when: "2026-06-08 18:22",
        subject: "Fragment overlapping tombstones",
        body: "",
        diff: r#"
diff --git a/src/memtable.rs b/src/memtable.rs
@@ -44 +44 @@ impl MemTable {
     pub fn delete_range(&self, range: Range<Key>, seq: SeqNo) {
-        self.tombstones.write().push(RangeTombstone { range, seq });
+        let mut tombstones = self.tombstones.write();
+        tombstones.push(RangeTombstone { range, seq });
+        // Keep the list as disjoint fragments, so a lookup is one binary search.
+        *tombstones = fragment(std::mem::take(&mut *tombstones));
     }

     fn covered(&self, key: &[u8], at: SeqNo) -> bool {
-        self.tombstones
-            .read()
-            .iter()
-            .any(|t| t.seq <= at && t.range.contains(key))
+        let tombstones = self.tombstones.read();
+        let at_or_after = tombstones.partition_point(|t| t.range.end.as_ref() <= key);
+        tombstones
+            .get(at_or_after)
+            .is_some_and(|t| t.seq <= at && t.range.contains(key))
     }
"#,
    },
    Seed {
        key: "c40", parents: &["c39"], author: MAREN, when: "2026-06-02 15:58",
        subject: "Document the on-disk format",
        body: "",
        diff: r#"
diff --git a/docs/format.md b/docs/format.md
@@ -0 +1 @@
+# The on-disk format
+
+A database directory holds a `MANIFEST`, one or more `NNNNNN.wal` files, and
+the tables, `NNNNNN.sst`.
+
+## Tables
+
+A table is a run of data blocks, an index block and a footer. Every block
+ends with a one-byte compression tag and a CRC32 of the block.
+
+| Field        | Size     |
+|--------------|----------|
+| index handle | varint×2 |
+| magic        | 8 bytes  |
"#,
    },
    Seed {
        key: "c39", parents: &["c38"], author: AIKO, when: "2026-05-27 11:34",
        subject: "Fix clippy::needless_borrow across the crate",
        body: "",
        diff: r#"
diff --git a/src/db.rs b/src/db.rs
@@ -44 +44 @@ impl Db {
     pub fn get(&self, key: &[u8]) -> Result<Option<Value>> {
-        if let Some(value) = self.active.load().get(&key) {
+        if let Some(value) = self.active.load().get(key) {
             return Ok(Some(value));
         }
-        for table in self.tables.read().iter().rev() {
-            if let Some(value) = table.get(&key)? {
+        for table in self.tables.read().iter().rev() {
+            if let Some(value) = table.get(key)? {
diff --git a/src/iter.rs b/src/iter.rs
@@ -9 +9 @@ impl<'a> MergingIter<'a> {
         let heap = sources
             .into_iter()
             .enumerate()
-            .filter_map(|(age, mut source)| source.next().map(|e| HeapEntry { e, age, source }))
+            .filter_map(|(age, mut source)| {
+                let e = source.next()?;
+                Some(HeapEntry { e, age, source })
+            })
             .collect();
"#,
    },
    Seed {
        key: "c38", parents: &["c36"], author: JONAS, when: "2026-05-19 14:51",
        subject: "CI: run miri over the arena",
        body: "",
        diff: r#"
diff --git a/.github/workflows/ci.yml b/.github/workflows/ci.yml
@@ -15 +15 @@ jobs:
       - run: cargo test --all-features
+
+  miri:
+    runs-on: ubuntu-latest
+    steps:
+      - uses: actions/checkout@v4
+      - uses: dtolnay/rust-toolchain@nightly
+        with:
+          components: miri
+      - run: cargo miri test arena::
"#,
    },
    Seed {
        key: "c37", parents: &["c35"], author: TOMAS, when: "2026-05-12 09:09",
        subject: "Persist range tombstones in a meta block",
        body: "",
        diff: r#"
diff --git a/src/sstable/builder.rs b/src/sstable/builder.rs
@@ -61 +61 @@ impl<W: Write> TableBuilder<W> {
     pub fn finish(mut self) -> io::Result<TableInfo> {
         self.flush_block()?;
+        let tombstones = self.write_meta_block("emberdb.range_del", &self.tombstones)?;
         let index = self.write_block(&self.index.finish())?;
-        self.write_footer(index)?;
+        self.write_footer(Footer { index, tombstones })?;
         Ok(self.info())
     }
"#,
    },
    Seed {
        key: "c36", parents: &["c34"], author: AIKO, when: "2026-05-05 16:12",
        subject: "Bench: compression ratio per codec",
        body: "",
        diff: r#"
diff --git a/benches/compression.rs b/benches/compression.rs
@@ -0 +1 @@
+use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
+use emberdb::compress::{Codec, NoCompression, Snappy, Zstd};
+
+fn ratio(c: &mut Criterion) {
+    let block = include_bytes!("data/block-4k.bin");
+    let mut group = c.benchmark_group("compress 4 KiB");
+    for codec in [&NoCompression as &dyn Codec, &Snappy, &Zstd::level(3)] {
+        group.bench_with_input(BenchmarkId::from_parameter(codec.name()), block, |b, block| {
+            b.iter(|| codec.compress(block))
+        });
+    }
+}
"#,
    },
    Seed {
        key: "c35", parents: &["c33"], author: TOMAS, when: "2026-04-28 10:26",
        subject: "Range tombstones in the memtable",
        body: "Db::delete_range(start..end) writes one tombstone instead of a delete\nper key. Reads check the tombstone list before the skip list.",
        diff: r#"
diff --git a/src/memtable.rs b/src/memtable.rs
@@ -10 +10 @@ pub struct MemTable {
     map: SkipMap<(Key, Reverse<SeqNo>), Value>,
+    tombstones: RwLock<Vec<RangeTombstone>>,
     size: AtomicUsize,
 }
@@ -42 +43 @@ impl MemTable {
+    /// Deletes every key in `range` as of `seq`, in one entry.
+    pub fn delete_range(&self, range: Range<Key>, seq: SeqNo) {
+        self.tombstones.write().push(RangeTombstone { range, seq });
+    }
+
+    fn covered(&self, key: &[u8], at: SeqNo) -> bool {
+        self.tombstones
+            .read()
+            .iter()
+            .any(|t| t.seq <= at && t.range.contains(key))
+    }
"#,
    },
    Seed {
        key: "c34", parents: &["c33"], author: MAREN, when: "2026-04-21 13:40",
        subject: "Rate-limit compaction writes",
        body: "Compaction could saturate the disk and starve foreground writes.\nCompactionOptions::max_bytes_per_sec caps it; the default is unlimited.",
        diff: r#"
diff --git a/src/compaction.rs b/src/compaction.rs
@@ -88 +88 @@ impl Compactor {
     fn write_output(&self, iter: &mut MergingIter<'_>) -> Result<TableInfo> {
         let mut builder = self.table_builder()?;
         while let Some(entry) = iter.next() {
             builder.add(entry.key(), entry.value())?;
+            if let Some(limiter) = &self.limiter {
+                limiter.acquire(entry.encoded_len());
+            }
         }
         builder.finish()
     }
diff --git a/src/options.rs b/src/options.rs
@@ -5 +5 @@ pub struct DbOptions {
     pub memtable_size: usize,
     pub cache: CacheOptions,
+    pub compaction: CompactionOptions,
+}
+
+#[derive(Clone, Debug, Default)]
+pub struct CompactionOptions {
+    /// Caps compaction writes, in bytes per second. `None` is unlimited.
+    pub max_bytes_per_sec: Option<u64>,
 }
"#,
    },
    Seed {
        key: "c33", parents: &["c32", "c28"], author: MAREN, when: "2026-04-06 17:19",
        subject: "Merge branch 'release/0.3'",
        body: "",
        diff: r#"
diff --git a/src/compaction.rs b/src/compaction.rs
@@ -54 +54 @@ impl Compactor {
     fn merge_inputs(&self, inputs: &[Arc<Table>]) -> Result<Vec<TableInfo>> {
-        let mut iter = MergingIter::new(inputs.iter().map(|t| t.iter()).collect());
+        let sources = inputs
+            .iter()
+            .filter(|t| t.entry_count() > 0)
+            .map(|t| t.iter())
+            .collect::<Vec<_>>();
+        if sources.is_empty() {
+            return Ok(Vec::new());
+        }
+        let mut iter = MergingIter::new(sources);
"#,
    },
    Seed {
        key: "c32", parents: &["c30", "c31"], author: MAREN, when: "2026-04-02 10:02",
        subject: "Merge pull request #57 from jweber/fix/wal-fsync",
        body: "Fsync the WAL directory after rotation",
        diff: r#"
diff --git a/src/wal.rs b/src/wal.rs
@@ -38 +38 @@ impl Wal {
     pub fn rotate(&mut self, number: u64) -> io::Result<()> {
         self.sync()?;
         let path = self.dir.join(format!("{number:06}.wal"));
         self.file = BufWriter::new(File::create(&path)?);
+        // The new file exists only once its directory entry is on disk.
+        File::open(&self.dir)?.sync_all()?;
         Ok(())
     }
diff --git a/tests/recovery.rs b/tests/recovery.rs
@@ -0 +1 @@
+//! A crash at any byte of a WAL write loses only that write.
+
+#[test]
+fn recovers_after_a_torn_write() {
+    let dir = tempfile::tempdir().unwrap();
+    let db = Db::open(dir.path(), DbOptions::default()).unwrap();
+    for i in 0..100u32 {
+        db.put(&i.to_be_bytes(), b"value").unwrap();
+    }
+    drop(db);
+    truncate_last_wal(dir.path(), 3);
+    let db = Db::open(dir.path(), DbOptions::default()).unwrap();
+    assert_eq!(db.get(&98u32.to_be_bytes()).unwrap().as_deref(), Some(&b"value"[..]));
+    assert_eq!(db.get(&99u32.to_be_bytes()).unwrap(), None);
+}
"#,
    },
    Seed {
        key: "c31", parents: &["c29"], author: JONAS, when: "2026-03-30 11:46",
        subject: "Test recovery after torn writes",
        body: "",
        diff: r#"
diff --git a/tests/recovery.rs b/tests/recovery.rs
@@ -0 +1 @@
+//! A crash at any byte of a WAL write loses only that write.
+
+#[test]
+fn recovers_after_a_torn_write() {
+    let dir = tempfile::tempdir().unwrap();
+    let db = Db::open(dir.path(), DbOptions::default()).unwrap();
+    for i in 0..100u32 {
+        db.put(&i.to_be_bytes(), b"value").unwrap();
+    }
+    drop(db);
+    truncate_last_wal(dir.path(), 3);
+    let db = Db::open(dir.path(), DbOptions::default()).unwrap();
+    assert_eq!(db.get(&98u32.to_be_bytes()).unwrap().as_deref(), Some(&b"value"[..]));
+    assert_eq!(db.get(&99u32.to_be_bytes()).unwrap(), None);
+}
"#,
    },
    Seed {
        key: "c30", parents: &["c27"], author: PRIYA, when: "2026-03-26 15:33",
        subject: "Per-level compaction statistics",
        body: "",
        diff: r#"
diff --git a/src/stats.rs b/src/stats.rs
@@ -0 +1 @@
+//! Counters a running database keeps about itself.
+
+#[derive(Default)]
+pub struct LevelStats {
+    pub bytes_read: u64,
+    pub bytes_written: u64,
+    pub duration: Duration,
+}
+
+impl LevelStats {
+    pub fn write_amplification(&self) -> f64 {
+        self.bytes_written as f64 / self.bytes_read.max(1) as f64
+    }
+}
diff --git a/src/compaction.rs b/src/compaction.rs
@@ -71 +71 @@ impl Compactor {
         let outputs = self.merge_inputs(&inputs)?;
+        self.stats.record(Level(compaction.level), LevelStats {
+            bytes_read: inputs.iter().map(|t| t.size()).sum(),
+            bytes_written: outputs.iter().map(|t| t.size).sum(),
+            duration: started.elapsed(),
+        });
         Ok(outputs)
"#,
    },
    Seed {
        key: "c29", parents: &["c27"], author: JONAS, when: "2026-03-24 09:57",
        subject: "Fsync the WAL directory after rotation",
        body: "A new WAL file is not durable until its directory entry is. A crash\nright after rotation could lose the whole file on ext4 with\ndata=writeback.",
        diff: r#"
diff --git a/src/wal.rs b/src/wal.rs
@@ -38 +38 @@ impl Wal {
     pub fn rotate(&mut self, number: u64) -> io::Result<()> {
         self.sync()?;
         let path = self.dir.join(format!("{number:06}.wal"));
         self.file = BufWriter::new(File::create(&path)?);
+        // The new file exists only once its directory entry is on disk.
+        File::open(&self.dir)?.sync_all()?;
         Ok(())
     }
"#,
    },
    Seed {
        key: "c28", parents: &["c26"], author: MAREN, when: "2026-03-11 12:30",
        subject: "Release 0.3.1",
        body: "",
        diff: r#"
diff --git a/Cargo.toml b/Cargo.toml
@@ -1 +1 @@
 [package]
 name = "emberdb"
-version = "0.3.0"
+version = "0.3.1"
 edition = "2021"
diff --git a/CHANGELOG.md b/CHANGELOG.md
@@ -2 +2 @@

+## 0.3.1 — 2026-03-11
+
+- Fix a panic when compacting a table whose every key was deleted (#52).
+
 ## 0.3.0 — 2026-02-18
"#,
    },
    Seed {
        key: "c27", parents: &["c25"], author: DEPENDABOT, when: "2026-03-09 06:01",
        subject: "Bump criterion from 0.5.1 to 0.6.0",
        body: "",
        diff: r#"
diff --git a/Cargo.toml b/Cargo.toml
@@ -21 +21 @@ zstd = { version = "0.13.1", optional = true }
 [dev-dependencies]
-criterion = "0.5.1"
+criterion = "0.6"
 proptest = "1.4"
"#,
    },
    Seed {
        key: "c26", parents: &["c24"], author: JONAS, when: "2026-03-05 14:08",
        subject: "Fix panic on an empty SSTable during compaction",
        body: "A table whose every key was deleted produced an empty index block, and\nthe reader indexed into it. Fixes #52.",
        diff: r#"
diff --git a/src/compaction.rs b/src/compaction.rs
@@ -54 +54 @@ impl Compactor {
     fn merge_inputs(&self, inputs: &[Arc<Table>]) -> Result<Vec<TableInfo>> {
-        let mut iter = MergingIter::new(inputs.iter().map(|t| t.iter()).collect());
+        let sources = inputs
+            .iter()
+            .filter(|t| t.entry_count() > 0)
+            .map(|t| t.iter())
+            .collect::<Vec<_>>();
+        if sources.is_empty() {
+            return Ok(Vec::new());
+        }
+        let mut iter = MergingIter::new(sources);
"#,
    },
    Seed {
        key: "c25", parents: &["c24"], author: TOMAS, when: "2026-03-02 10:20",
        subject: "Iterator::seek_for_prev",
        body: "",
        diff: r#"
diff --git a/src/iter.rs b/src/iter.rs
@@ -61 +61 @@ impl<'a> MergingIter<'a> {
+    /// Positions the iterator at the last key at or before `key`.
+    pub fn seek_for_prev(&mut self, key: &[u8]) {
+        for source in self.sources_mut() {
+            source.seek_for_prev(key);
+        }
+        self.direction = Direction::Backward;
+        self.rebuild_heap();
+    }
"#,
    },
];

/// The commit a fetch from origin brings in, on top of `origin/main`.
#[rustfmt::skip]
pub const FETCHED: Seed = Seed {
    key: "c61", parents: &["c56"], author: JONAS, when: "2026-10-17 08:51",
    subject: "Fix a flaky compaction test on Windows",
    body: "The test raced the background compaction thread for the table file.\nIt now waits on Db::wait_for_compaction() first.",
    diff: r#"
diff --git a/src/compaction.rs b/src/compaction.rs
@@ -14 +14 @@ mod tests {
     #[test]
     fn compacts_level0_into_level1() {
         let db = test_db();
         fill(&db, 4 * MEMTABLE_SIZE);
-        thread::sleep(Duration::from_millis(200));
+        db.wait_for_compaction();
         assert_eq!(db.level_counts()[0], 0);
         assert!(db.level_counts()[1] > 0);
     }
"#,
};
