use std::num::NonZeroUsize;
use std::sync::Arc;

use lru::LruCache;

use crate::types::{RenderAssetKey, RgbaImage};

/// Default `128 MB` RGBA bitmap cache budget (`TECH-02` Section 6.2).
pub const DEFAULT_CACHE_BUDGET_BYTES: usize = 128 * 1024 * 1024;

/// Cache utilization snapshot for diagnostics and tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheStats {
    /// Number of resident entries.
    pub entries: usize,
    /// Total pixel buffer bytes currently retained.
    pub current_bytes: usize,
    /// Configured maximum byte budget.
    pub max_bytes: usize,
}

/// Memory-bounded LRU cache for rasterized Mermaid, LaTeX, and image bitmaps.
#[derive(Debug)]
pub struct RenderCache {
    inner: LruCache<RenderAssetKey, Arc<RgbaImage>>,
    current_bytes: usize,
    max_bytes: usize,
}

impl Default for RenderCache {
    fn default() -> Self {
        Self::new(DEFAULT_CACHE_BUDGET_BYTES)
    }
}

impl RenderCache {
    /// Creates a cache enforcing `max_bytes` total RGBA buffer footprint.
    pub fn new(max_bytes: usize) -> Self {
        Self {
            inner: LruCache::unbounded(),
            current_bytes: 0,
            max_bytes: max_bytes.max(1),
        }
    }

    /// Creates a cache with both entry cap and byte budget.
    pub fn with_max_entries(max_bytes: usize, max_entries: NonZeroUsize) -> Self {
        Self {
            inner: LruCache::new(max_entries),
            current_bytes: 0,
            max_bytes: max_bytes.max(1),
        }
    }

    /// Looks up a cached bitmap, updating its recency on hit (`< 2 ms` budget).
    pub fn get(&mut self, key: &RenderAssetKey) -> Option<Arc<RgbaImage>> {
        self.inner.get(key).map(Arc::clone)
    }

    /// Inserts a rasterized bitmap, evicting LRU entries until `current_bytes <= max_bytes`.
    pub fn insert(&mut self, key: RenderAssetKey, image: Arc<RgbaImage>) {
        let new_bytes = image.byte_len();
        if new_bytes > self.max_bytes {
            return;
        }

        if let Some(prev) = self.inner.put(key, image) {
            self.current_bytes = self.current_bytes.saturating_sub(prev.byte_len());
        }
        self.current_bytes = self.current_bytes.saturating_add(new_bytes);

        while self.current_bytes > self.max_bytes {
            let Some((_, evicted)) = self.inner.pop_lru() else {
                self.current_bytes = 0;
                break;
            };
            self.current_bytes = self.current_bytes.saturating_sub(evicted.byte_len());
        }
    }

    /// Returns total bytes currently held in the cache.
    pub fn current_bytes(&self) -> usize {
        self.current_bytes
    }

    /// Returns number of cached entries.
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Returns `true` when no entries are cached.
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Clears all cached bitmaps.
    pub fn clear(&mut self) {
        self.inner.clear();
        self.current_bytes = 0;
    }

    /// Returns current cache statistics.
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            entries: self.inner.len(),
            current_bytes: self.current_bytes,
            max_bytes: self.max_bytes,
        }
    }
}
