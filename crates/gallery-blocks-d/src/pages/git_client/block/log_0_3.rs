//! The commits up to `v0.3.0`, newest first, back to the first one.

use super::data::{AIKO, DEPENDABOT, JONAS, MAREN, PRIYA, Seed, TOMAS};

#[rustfmt::skip]
pub const UP_TO_0_3: &[Seed] = &[
    Seed {
        key: "c24", parents: &["c23"], author: MAREN, when: "2026-02-18 16:45",
        subject: "Release 0.3.0",
        body: "",
        diff: r#"
diff --git a/Cargo.toml b/Cargo.toml
@@ -1 +1 @@
 [package]
 name = "emberdb"
-version = "0.2.0"
+version = "0.3.0"
 edition = "2021"
-rust-version = "1.74"
+rust-version = "1.76"
diff --git a/CHANGELOG.md b/CHANGELOG.md
@@ -2 +2 @@

+## 0.3.0 — 2026-02-18
+
+- Pluggable block compression: Snappy (default) and Zstd with dictionaries.
+- A manifest of version edits; `Db::open` recovers from it.
+- MSRV is now 1.76.
+
 ## 0.2.0 — 2025-12-15
"#,
    },
    Seed {
        key: "c23", parents: &["c22"], author: DEPENDABOT, when: "2026-02-10 06:02",
        subject: "Bump crc32fast from 1.3.2 to 1.4.2",
        body: "",
        diff: r#"
diff --git a/Cargo.toml b/Cargo.toml
@@ -11 +11 @@ [dependencies]
 arc-swap = "1.6"
-crc32fast = "1.3.2"
+crc32fast = "1.4.2"
 crossbeam-skiplist = "0.1"
"#,
    },
    Seed {
        key: "c22", parents: &["c20", "c21"], author: MAREN, when: "2026-02-03 11:11",
        subject: "Merge pull request #41 from aiko/compression",
        body: "Pluggable block compression",
        diff: r#"
diff --git a/src/compress.rs b/src/compress.rs
@@ -31 +31 @@ impl Codec for Snappy {
+
+#[cfg(feature = "zstd")]
+pub struct Zstd {
+    level: i32,
+    dictionary: Option<Arc<[u8]>>,
+}
+
+#[cfg(feature = "zstd")]
+impl Codec for Zstd {
+    fn tag(&self) -> u8 { 2 }
+    fn compress(&self, block: &[u8]) -> Vec<u8> {
+        match &self.dictionary {
+            Some(dict) => zstd::bulk::Compressor::with_dictionary(self.level, dict)
+                .and_then(|mut c| c.compress(block)),
+            None => zstd::bulk::compress(block, self.level),
+        }
+        .expect("zstd compresses any block")
+    }
diff --git a/Cargo.toml b/Cargo.toml
@@ -16 +16 @@ snap = { version = "1.1", optional = true }
 thiserror = "1"
+zstd = { version = "0.13.1", optional = true }
+
+[features]
+default = ["snappy"]
+snappy = ["dep:snap"]
+zstd = ["dep:zstd"]
"#,
    },
    Seed {
        key: "c21", parents: &["c19"], author: AIKO, when: "2026-01-27 13:50",
        subject: "Zstd codec with dictionary support",
        body: "",
        diff: r#"
diff --git a/src/compress.rs b/src/compress.rs
@@ -31 +31 @@ impl Codec for Snappy {
+
+#[cfg(feature = "zstd")]
+pub struct Zstd {
+    level: i32,
+    dictionary: Option<Arc<[u8]>>,
+}
+
+#[cfg(feature = "zstd")]
+impl Codec for Zstd {
+    fn tag(&self) -> u8 { 2 }
+    fn compress(&self, block: &[u8]) -> Vec<u8> {
+        match &self.dictionary {
+            Some(dict) => zstd::bulk::Compressor::with_dictionary(self.level, dict)
+                .and_then(|mut c| c.compress(block)),
+            None => zstd::bulk::compress(block, self.level),
+        }
+        .expect("zstd compresses any block")
+    }
diff --git a/Cargo.toml b/Cargo.toml
@@ -16 +16 @@ snap = { version = "1.1", optional = true }
 thiserror = "1"
+zstd = { version = "0.13.1", optional = true }
+
+[features]
+default = ["snappy"]
+snappy = ["dep:snap"]
+zstd = ["dep:zstd"]
"#,
    },
    Seed {
        key: "c20", parents: &["c18"], author: MAREN, when: "2026-01-22 18:27",
        subject: "Recover the version set from the manifest",
        body: "",
        diff: r#"
diff --git a/src/manifest.rs b/src/manifest.rs
@@ -12 +12 @@ pub struct Manifest {
+impl Manifest {
+    pub fn recover(&self) -> io::Result<VersionSet> {
+        let mut versions = VersionSet::empty();
+        for record in self.log.replay()? {
+            versions.apply(VersionEdit::decode(&record?)?);
+        }
+        Ok(versions)
+    }
+}
diff --git a/src/db.rs b/src/db.rs
@@ -12 +12 @@ impl Db {
     pub fn open(path: impl AsRef<Path>, options: DbOptions) -> Result<Self> {
         let dir = path.as_ref().to_owned();
-        let tables = Vec::new();
+        let versions = match Manifest::open(&dir) {
+            Ok(manifest) => manifest.recover()?,
+            Err(e) if e.kind() == io::ErrorKind::NotFound => VersionSet::empty(),
+            Err(e) => return Err(e.into()),
+        };
+        let tables = versions.current().tables().to_vec();
"#,
    },
    Seed {
        key: "c19", parents: &["c17"], author: AIKO, when: "2026-01-19 09:18",
        subject: "Snappy codec behind the `snappy` feature",
        body: "",
        diff: r#"
diff --git a/src/compress.rs b/src/compress.rs
@@ -16 +16 @@ impl Codec for NoCompression {
+
+#[cfg(feature = "snappy")]
+pub struct Snappy;
+
+#[cfg(feature = "snappy")]
+impl Codec for Snappy {
+    fn tag(&self) -> u8 { 1 }
+    fn compress(&self, block: &[u8]) -> Vec<u8> {
+        snap::raw::Encoder::new().compress_vec(block).expect("snappy never fails on a block")
+    }
diff --git a/Cargo.toml b/Cargo.toml
@@ -14 +14 @@ parking_lot = "0.12"
+snap = { version = "1.1", optional = true }
 thiserror = "1"
"#,
    },
    Seed {
        key: "c18", parents: &["c16"], author: MAREN, when: "2026-01-14 15:42",
        subject: "Manifest with version edits",
        body: "",
        diff: r#"
diff --git a/src/manifest.rs b/src/manifest.rs
@@ -0 +1 @@
+//! The manifest: a log of version edits, replayed on open.
+
+pub enum VersionEdit {
+    AddTable { level: usize, table: TableInfo },
+    RemoveTable { level: usize, id: TableId },
+    SetLastSequence(SeqNo),
+}
+
+pub struct Manifest {
+    log: Wal,
+}
"#,
    },
    Seed {
        key: "c17", parents: &["c16"], author: AIKO, when: "2026-01-12 10:05",
        subject: "Compression trait with a no-op codec",
        body: "",
        diff: r#"
diff --git a/src/compress.rs b/src/compress.rs
@@ -0 +1 @@
+//! Block compression, behind one small trait.
+
+pub trait Codec: Send + Sync {
+    fn tag(&self) -> u8;
+    fn compress(&self, block: &[u8]) -> Vec<u8>;
+    fn decompress(&self, block: &[u8]) -> io::Result<Vec<u8>>;
+}
+
+pub struct NoCompression;
+
+impl Codec for NoCompression {
+    fn tag(&self) -> u8 { 0 }
+    fn compress(&self, block: &[u8]) -> Vec<u8> { block.to_vec() }
+    fn decompress(&self, block: &[u8]) -> io::Result<Vec<u8>> { Ok(block.to_vec()) }
+}
"#,
    },
    Seed {
        key: "c16", parents: &["c15"], author: MAREN, when: "2025-12-15 14:30",
        subject: "Release 0.2.0",
        body: "",
        diff: r#"
diff --git a/Cargo.toml b/Cargo.toml
@@ -1 +1 @@
 [package]
 name = "emberdb"
-version = "0.1.0"
+version = "0.2.0"
 edition = "2021"
 rust-version = "1.74"
diff --git a/CHANGELOG.md b/CHANGELOG.md
@@ -2 +2 @@

+## 0.2.0 — 2025-12-15
+
+- `Db::scan` over a merging iterator.
+- Leveled compaction.
+- A sharded LRU block cache, configured through `CacheOptions`.
+
 ## 0.1.0 — 2025-10-08
"#,
    },
    Seed {
        key: "c15", parents: &["c14"], author: PRIYA, when: "2025-12-09 11:53",
        subject: "Expose CacheOptions on DbOptions",
        body: "",
        diff: r#"
diff --git a/src/options.rs b/src/options.rs
@@ -0 +1 @@
+//! What a database is opened with.
+
+#[derive(Clone, Debug)]
+pub struct DbOptions {
+    pub memtable_size: usize,
+    pub cache: CacheOptions,
+}
+
+#[derive(Clone, Debug)]
+pub struct CacheOptions {
+    pub capacity: usize,
+    pub shards: usize,
+}
+
+impl Default for CacheOptions {
+    fn default() -> Self {
+        Self { capacity: 64 << 20, shards: 16 }
+    }
+}
diff --git a/src/cache.rs b/src/cache.rs
@@ -6 +6 @@ pub struct BlockCache {
 impl BlockCache {
+    pub fn new(options: &CacheOptions) -> Self {
+        let per_shard = options.capacity / options.shards;
+        let shards = (0..options.shards)
+            .map(|_| Mutex::new(LruCache::new(per_shard)))
+            .collect();
+        Self { shards }
+    }
+
     fn shard(&self, key: &BlockKey) -> &Mutex<LruCache<BlockKey, Arc<Block>>> {
"#,
    },
    Seed {
        key: "c14", parents: &["c13"], author: PRIYA, when: "2025-12-02 16:20",
        subject: "Sharded LRU block cache",
        body: "Sixteen shards, each an LRU behind its own mutex. Hit rate on the\nYCSB-B mix: 93%.",
        diff: r#"
diff --git a/src/cache.rs b/src/cache.rs
@@ -0 +1 @@
+//! A sharded LRU cache of decoded blocks.
+
+pub struct BlockCache {
+    shards: Box<[Mutex<LruCache<BlockKey, Arc<Block>>>]>,
+}
+
+impl BlockCache {
+    fn shard(&self, key: &BlockKey) -> &Mutex<LruCache<BlockKey, Arc<Block>>> {
+        &self.shards[key.hash() as usize % self.shards.len()]
+    }
+}
diff --git a/src/sstable/reader.rs b/src/sstable/reader.rs
@@ -16 +16 @@ impl Table {
     pub fn get(&self, key: &[u8]) -> io::Result<Option<Value>> {
         let Some(handle) = self.index.seek(key) else {
             return Ok(None);
         };
-        let block = Block::read(&self.file, handle)?;
+        let block = self.cache.get_or_insert((self.id, handle.offset), || {
+            Block::read(&self.file, handle)
+        })?;
         Ok(block.get(key))
     }
"#,
    },
    Seed {
        key: "c13", parents: &["c12"], author: JONAS, when: "2025-11-20 09:44",
        subject: "Criterion benchmarks for put and get",
        body: "",
        diff: r#"
diff --git a/benches/put_get.rs b/benches/put_get.rs
@@ -0 +1 @@
+use criterion::{Criterion, criterion_group, criterion_main};
+use emberdb::{Db, DbOptions};
+
+fn put_get(c: &mut Criterion) {
+    let dir = tempfile::tempdir().unwrap();
+    let db = Db::open(dir.path(), DbOptions::default()).unwrap();
+    c.bench_function("put 100B", |b| {
+        let mut i = 0u64;
+        b.iter(|| {
+            db.put(&i.to_be_bytes(), &[0u8; 100]).unwrap();
+            i += 1;
+        })
+    });
+}
+
+criterion_group!(benches, put_get);
+criterion_main!(benches);
diff --git a/Cargo.toml b/Cargo.toml
@@ -16 +16 @@ thiserror = "1"
+
+[dev-dependencies]
+criterion = "0.5.1"
+tempfile = "3.10.1"
+
+[[bench]]
+name = "put_get"
+harness = false
"#,
    },
    Seed {
        key: "c12", parents: &["c11"], author: TOMAS, when: "2025-11-12 13:16",
        subject: "Fix off-by-one in block restart points",
        body: "Fixes #12.",
        diff: r#"
diff --git a/src/sstable/block.rs b/src/sstable/block.rs
@@ -47 +47 @@ impl<'a> BlockIter<'a> {
     fn seek_restart(&mut self, key: &[u8]) {
-        let (mut lo, mut hi) = (0, self.restarts.len());
+        let (mut lo, mut hi) = (0, self.restarts.len() - 1);
         while lo < hi {
             let mid = (lo + hi + 1) / 2;
             if self.key_at_restart(mid) <= key {
                 lo = mid;
             } else {
                 hi = mid - 1;
             }
         }
"#,
    },
    Seed {
        key: "c11", parents: &["c10"], author: MAREN, when: "2025-11-03 19:05",
        subject: "Leveled compaction, first pass",
        body: "",
        diff: r#"
diff --git a/src/compaction.rs b/src/compaction.rs
@@ -0 +1 @@
+//! Leveled compaction: level 0 overlaps, every level below it does not.
+
+pub struct Compactor {
+    levels: usize,
+    level0_trigger: usize,
+}
+
+impl Compactor {
+    pub fn needs_compaction(&self, tables: &[TableInfo]) -> bool {
+        tables.iter().filter(|t| t.level == 0).count() >= self.level0_trigger
+    }
+
+    pub fn pick(&self, version: &Version) -> Option<Compaction> {
+        let level = (0..self.levels).max_by(|a, b| {
+            version.score(*a).total_cmp(&version.score(*b))
+        })?;
+        Some(Compaction::new(level, version.overlapping(level)))
+    }
+}
diff --git a/src/db.rs b/src/db.rs
@@ -58 +58 @@ impl Db {
     fn flush(&self, table: Arc<MemTable>) -> Result<()> {
         let info = self.write_level0(&table)?;
         self.tables.write().push(info);
+        if self.compactor.needs_compaction(&self.tables.read()) {
+            self.compactor.schedule();
+        }
         Ok(())
     }
"#,
    },
    Seed {
        key: "c10", parents: &["c09"], author: TOMAS, when: "2025-10-21 10:37",
        subject: "Db::scan over a merging iterator",
        body: "",
        diff: r#"
diff --git a/src/iter.rs b/src/iter.rs
@@ -0 +1 @@
+//! Merging sorted sources into one sorted stream, newest version first.
+
+pub struct MergingIter<'a> {
+    heap: BinaryHeap<HeapEntry<'a>>,
+}
+
+impl<'a> MergingIter<'a> {
+    pub fn new(sources: Vec<Box<dyn EntryIter + 'a>>) -> Self {
+        let heap = sources
+            .into_iter()
+            .enumerate()
+            .filter_map(|(age, mut source)| source.next().map(|e| HeapEntry { e, age, source }))
+            .collect();
+        Self { heap }
+    }
+}
diff --git a/src/db.rs b/src/db.rs
@@ -31 +31 @@ impl Db {
+    /// Every entry with a key in `range`, in order, newest version only.
+    pub fn scan(&self, range: impl RangeBounds<[u8]>) -> Result<Scan<'_>> {
+        let mut sources: Vec<Box<dyn EntryIter + '_>> = Vec::new();
+        sources.push(Box::new(self.active.load().range(&range)));
+        for table in self.tables.read().iter() {
+            sources.push(Box::new(table.range(&range)?));
+        }
+        Ok(Scan::new(MergingIter::new(sources)))
+    }
"#,
    },
    Seed {
        key: "c09", parents: &["c08"], author: MAREN, when: "2025-10-08 15:00",
        subject: "Release 0.1.0",
        body: "",
        diff: r#"
diff --git a/Cargo.toml b/Cargo.toml
@@ -1 +1 @@
 [package]
 name = "emberdb"
-version = "0.1.0-dev"
+version = "0.1.0"
 edition = "2021"
diff --git a/CHANGELOG.md b/CHANGELOG.md
@@ -0 +1 @@
+# Changelog
+
+## 0.1.0 — 2025-10-08
+
+First release. A skip-list memtable, a CRC-framed write-ahead log, and
+level-0 SSTables with a binary-searched index.
"#,
    },
    Seed {
        key: "c08", parents: &["c07"], author: PRIYA, when: "2025-10-06 12:48",
        subject: "README: usage, guarantees and design notes",
        body: "",
        diff: r#"
diff --git a/README.md b/README.md
@@ -3 +3 @@
 An embedded, log-structured key-value store for Rust.

-Work in progress. Nothing here is stable yet.
+```rust
+let db = emberdb::Db::open("data", DbOptions::default())?;
+db.put(b"answer", b"42")?;
+assert_eq!(db.get(b"answer")?.as_deref(), Some(&b"42"[..]));
+```
+
+## Guarantees
+
+A write is durable once `put` returns. Reads see every write that returned
+before them. A crash loses nothing that was acknowledged.
"#,
    },
    Seed {
        key: "c07", parents: &["c06"], author: MAREN, when: "2025-09-30 17:21",
        subject: "Flush full memtables to level-0 tables",
        body: "",
        diff: r#"
diff --git a/src/db.rs b/src/db.rs
@@ -0 +1 @@
+//! The database: one active memtable, the immutable ones being flushed, and the tables.
+
+pub struct Db {
+    active: ArcSwap<MemTable>,
+    wal: Mutex<Wal>,
+    options: DbOptions,
+}
+
+impl Db {
+    pub fn put(&self, key: &[u8], value: &[u8]) -> Result<()> {
+        self.wal.lock().append(&encode_put(key, value))?;
+        let table = self.active.load();
+        table.put(key.into(), value.into());
+        if table.is_full(self.options.memtable_size) {
+            self.rotate_memtable()?;
+        }
+        Ok(())
+    }
+}
diff --git a/src/memtable.rs b/src/memtable.rs
@@ -24 +24 @@ impl MemTable {
     pub fn get(&self, key: &[u8]) -> Option<Value> {
         self.map.get(key).map(|entry| entry.value().clone())
     }
+
+    /// Roughly how many bytes the table holds, keys and values together.
+    pub fn approximate_size(&self) -> usize {
+        self.size.load(Ordering::Relaxed)
+    }
+
+    /// Whether the next write should go to a fresh table.
+    pub fn is_full(&self, limit: usize) -> bool {
+        self.approximate_size() >= limit
+    }
 }
"#,
    },
    Seed {
        key: "c06", parents: &["c05"], author: JONAS, when: "2025-09-23 08:12",
        subject: "CI: test on stable, beta and nightly",
        body: "",
        diff: r#"
diff --git a/.github/workflows/ci.yml b/.github/workflows/ci.yml
@@ -0 +1 @@
+name: CI
+on: [push, pull_request]
+
+jobs:
+  test:
+    strategy:
+      matrix:
+        toolchain: [stable, beta, nightly]
+    runs-on: ubuntu-latest
+    steps:
+      - uses: actions/checkout@v4
+      - uses: dtolnay/rust-toolchain@master
+        with:
+          toolchain: ${{ matrix.toolchain }}
+      - run: cargo test --all-features
"#,
    },
    Seed {
        key: "c05", parents: &["c04"], author: TOMAS, when: "2025-09-18 14:55",
        subject: "SSTable reader with a binary-searched index",
        body: "",
        diff: r#"
diff --git a/src/sstable/reader.rs b/src/sstable/reader.rs
@@ -0 +1 @@
+//! Opens a table and answers point lookups from it.
+
+pub struct Table {
+    file: File,
+    index: Block,
+}
+
+impl Table {
+    pub fn open(file: File) -> io::Result<Self> {
+        let footer = Footer::read(&file)?;
+        let index = Block::read(&file, footer.index)?;
+        Ok(Self { file, index })
+    }
+
+    pub fn get(&self, key: &[u8]) -> io::Result<Option<Value>> {
+        let Some(handle) = self.index.seek(key) else {
+            return Ok(None);
+        };
+        let block = Block::read(&self.file, handle)?;
+        Ok(block.get(key))
+    }
+}
"#,
    },
    Seed {
        key: "c04", parents: &["c03"], author: MAREN, when: "2025-09-15 09:30",
        subject: "SSTable builder and block format",
        body: "",
        diff: r#"
diff --git a/src/sstable/builder.rs b/src/sstable/builder.rs
@@ -0 +1 @@
+//! Writes one sorted run of entries out as a table.
+
+use super::block::BlockBuilder;
+
+pub struct TableBuilder<W: Write> {
+    out: W,
+    data: BlockBuilder,
+    index: BlockBuilder,
+    offset: u64,
+    last_key: Vec<u8>,
+}
+
+impl<W: Write> TableBuilder<W> {
+    pub fn add(&mut self, key: &[u8], value: &[u8]) -> io::Result<()> {
+        debug_assert!(key > self.last_key.as_slice(), "keys arrive in order");
+        self.data.add(key, value);
+        if self.data.estimated_size() >= BLOCK_SIZE {
+            self.flush_block()?;
+        }
+        self.last_key = key.to_vec();
+        Ok(())
+    }
+}
diff --git a/src/sstable/block.rs b/src/sstable/block.rs
@@ -0 +1 @@
+//! A block: prefix-compressed entries with a restart point every few keys.
+
+pub struct BlockBuilder {
+    buf: Vec<u8>,
+    restarts: Vec<u32>,
+    interval: usize,
+    count: usize,
+    last: Vec<u8>,
+}
+
+impl BlockBuilder {
+    pub fn add(&mut self, key: &[u8], value: &[u8]) {
+        let shared = if self.count % self.interval == 0 {
+            self.restarts.push(self.buf.len() as u32);
+            0
+        } else {
+            common_prefix(&self.last, key)
+        };
+        varint::put(&mut self.buf, shared);
+        varint::put(&mut self.buf, key.len() - shared);
+        varint::put(&mut self.buf, value.len());
+        self.buf.extend_from_slice(&key[shared..]);
+        self.buf.extend_from_slice(value);
+        self.last = key.to_vec();
+        self.count += 1;
+    }
+}
"#,
    },
    Seed {
        key: "c03", parents: &["c02"], author: MAREN, when: "2025-09-09 11:02",
        subject: "Write-ahead log with CRC32-framed records",
        body: "",
        diff: r#"
diff --git a/src/wal.rs b/src/wal.rs
@@ -0 +1 @@
+//! The write-ahead log: every write, framed and checksummed, before it is acknowledged.
+
+use crc32fast::Hasher;
+
+const HEADER: usize = 4 + 4;
+
+pub struct Wal {
+    file: BufWriter<File>,
+    dir: PathBuf,
+}
+
+impl Wal {
+    /// Appends one record: its length, its CRC32, then the bytes.
+    pub fn append(&mut self, record: &[u8]) -> io::Result<()> {
+        let mut hasher = Hasher::new();
+        hasher.update(record);
+        self.file.write_all(&(record.len() as u32).to_le_bytes())?;
+        self.file.write_all(&hasher.finalize().to_le_bytes())?;
+        self.file.write_all(record)
+    }
+}
diff --git a/Cargo.toml b/Cargo.toml
@@ -10 +10 @@ repository = "https://github.com/emberdb/emberdb"
 [dependencies]
+crc32fast = "1.3.2"
 crossbeam-skiplist = "0.1"
"#,
    },
    Seed {
        key: "c02", parents: &["c01"], author: MAREN, when: "2025-09-04 16:40",
        subject: "Memtable backed by a lock-free skip list",
        body: "",
        diff: r#"
diff --git a/src/memtable.rs b/src/memtable.rs
@@ -0 +1 @@
+//! The in-memory table every write lands in first.
+
+use crossbeam_skiplist::SkipMap;
+
+use crate::{Key, Value};
+
+/// Writes since the last flush, sorted by key.
+pub struct MemTable {
+    map: SkipMap<Key, Value>,
+    size: AtomicUsize,
+}
+
+impl MemTable {
+    pub fn new() -> Self {
+        Self { map: SkipMap::new(), size: AtomicUsize::new(0) }
+    }
+
+    pub fn put(&self, key: Key, value: Value) {
+        self.size.fetch_add(key.len() + value.len(), Ordering::Relaxed);
+        self.map.insert(key, value);
+    }
+
+    pub fn get(&self, key: &[u8]) -> Option<Value> {
+        self.map.get(key).map(|entry| entry.value().clone())
+    }
+}
diff --git a/src/lib.rs b/src/lib.rs
@@ -5 +5 @@
 #![warn(missing_docs)]

+mod memtable;
+
 pub type Key = bytes::Bytes;
 pub type Value = bytes::Bytes;
"#,
    },
    Seed {
        key: "c01", parents: &[], author: MAREN, when: "2025-09-02 10:14",
        subject: "Initial commit",
        body: "",
        diff: r#"
diff --git a/Cargo.toml b/Cargo.toml
@@ -0 +1 @@
+[package]
+name = "emberdb"
+version = "0.1.0-dev"
+edition = "2021"
+rust-version = "1.74"
+description = "An embedded, log-structured key-value store"
+license = "MIT OR Apache-2.0"
+repository = "https://github.com/emberdb/emberdb"
+
+[dependencies]
+crossbeam-skiplist = "0.1"
+parking_lot = "0.12"
+thiserror = "1"
diff --git a/README.md b/README.md
@@ -0 +1 @@
+# emberdb
+
+An embedded, log-structured key-value store for Rust.
+
+Work in progress. Nothing here is stable yet.
diff --git a/src/lib.rs b/src/lib.rs
@@ -0 +1 @@
+//! emberdb: an embedded, log-structured key-value store.
+
+#![forbid(unsafe_code)]
+#![warn(missing_docs)]
+
+pub type Key = bytes::Bytes;
+pub type Value = bytes::Bytes;
"#,
    },
];
