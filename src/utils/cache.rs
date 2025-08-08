//! # WebPDF Caching Utilities
//!
//! Comprehensive caching system for the WebPDF browser engine.
//! Provides efficient caching mechanisms for parsed documents, computed styles,
//! text measurements, and other expensive operations.

use crate::utils::{WebPdfError, WebPdfResult};
use std::collections::HashMap;
use std::hash::Hash;
use std::time::{Duration, Instant};

/// Generic LRU (Least Recently Used) cache implementation
pub struct LruCache<K, V> {
    /// Maximum number of entries in the cache
    capacity: usize,
    /// Storage for cache entries
    entries: HashMap<K, CacheEntry<V>>,
    /// Access order tracking for LRU eviction
    access_order: Vec<K>,
    /// Cache statistics
    stats: CacheStats,
}

/// Cache entry with metadata
#[derive(Debug, Clone)]
pub struct CacheEntry<V> {
    /// Cached value
    pub value: V,
    /// When the entry was created
    pub created_at: Instant,
    /// When the entry was last accessed
    pub last_accessed: Instant,
    /// Number of times accessed
    pub access_count: u64,
    /// Entry size in bytes (approximate)
    pub size_bytes: usize,
}

/// Cache statistics for monitoring performance
#[derive(Debug, Clone, Default)]
pub struct CacheStats {
    /// Total cache hits
    pub hits: u64,
    /// Total cache misses
    pub misses: u64,
    /// Total number of evictions
    pub evictions: u64,
    /// Total memory usage in bytes
    pub memory_usage: usize,
    /// Peak memory usage in bytes
    pub peak_memory_usage: usize,
}

/// Time-based cache for temporary storage with TTL
pub struct TtlCache<K, V> {
    /// Storage for cache entries with expiration
    entries: HashMap<K, TtlEntry<V>>,
    /// Default time-to-live for entries
    default_ttl: Duration,
    /// Cache statistics
    stats: CacheStats,
}

/// TTL cache entry with expiration time
#[derive(Debug, Clone)]
pub struct TtlEntry<V> {
    /// Cached value
    pub value: V,
    /// When the entry expires
    pub expires_at: Instant,
    /// Entry size in bytes (approximate)
    pub size_bytes: usize,
}

/// Cache configuration options
#[derive(Debug, Clone)]
pub struct CacheConfig {
    /// Maximum cache capacity
    pub max_capacity: usize,
    /// Default TTL for time-based caches
    pub default_ttl: Duration,
    /// Enable cache statistics collection
    pub enable_stats: bool,
    /// Memory limit in bytes
    pub memory_limit: usize,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            max_capacity: 1000,
            default_ttl: Duration::from_secs(300), // 5 minutes
            enable_stats: true,
            memory_limit: 50 * 1024 * 1024, // 50MB
        }
    }
}

impl<K, V> LruCache<K, V>
where
    K: Eq + Hash + Clone,
    V: Clone,
{
    /// Create a new LRU cache with specified capacity
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            entries: HashMap::new(),
            access_order: Vec::new(),
            stats: CacheStats::default(),
        }
    }

    /// Create a new LRU cache with configuration
    pub fn with_config(config: CacheConfig) -> Self {
        Self {
            capacity: config.max_capacity,
            entries: HashMap::new(),
            access_order: Vec::new(),
            stats: CacheStats::default(),
        }
    }

    /// Get a value from the cache
    pub fn get(&mut self, key: &K) -> Option<V> {
        if let Some(entry) = self.entries.get_mut(key) {
            // Update access metadata
            entry.last_accessed = Instant::now();
            entry.access_count += 1;
            
            // Update statistics
            self.stats.hits += 1;
            
            let value = entry.value.clone();
            
            // Update access order (after borrowing from entries is done)
            self.update_access_order(key.clone());
            
            Some(value)
        } else {
            self.stats.misses += 1;
            None
        }
    }

    /// Insert a value into the cache
    pub fn insert(&mut self, key: K, value: V, size_bytes: usize) -> WebPdfResult<()> {
        let now = Instant::now();
        
        // Check if we need to evict entries
        if self.entries.len() >= self.capacity && !self.entries.contains_key(&key) {
            self.evict_lru()?;
        }

        // Create cache entry
        let entry = CacheEntry {
            value,
            created_at: now,
            last_accessed: now,
            access_count: 1,
            size_bytes,
        };

        // Insert or update entry
        if let Some(old_entry) = self.entries.insert(key.clone(), entry) {
            // Update memory usage
            self.stats.memory_usage = self.stats.memory_usage
                .saturating_add(size_bytes)
                .saturating_sub(old_entry.size_bytes);
        } else {
            self.stats.memory_usage += size_bytes;
            self.access_order.push(key.clone());
        }

        // Update peak memory usage
        if self.stats.memory_usage > self.stats.peak_memory_usage {
            self.stats.peak_memory_usage = self.stats.memory_usage;
        }

        // Update access order
        self.update_access_order(key);

        Ok(())
    }

    /// Remove a specific key from the cache
    pub fn remove(&mut self, key: &K) -> Option<V> {
        if let Some(entry) = self.entries.remove(key) {
            self.stats.memory_usage = self.stats.memory_usage.saturating_sub(entry.size_bytes);
            self.access_order.retain(|k| k != key);
            Some(entry.value)
        } else {
            None
        }
    }

    /// Clear all entries from the cache
    pub fn clear(&mut self) {
        self.entries.clear();
        self.access_order.clear();
        self.stats.memory_usage = 0;
    }

    /// Get current cache size
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if cache is empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Get cache statistics
    pub fn stats(&self) -> &CacheStats {
        &self.stats
    }

    /// Get cache hit ratio
    pub fn hit_ratio(&self) -> f64 {
        let total = self.stats.hits + self.stats.misses;
        if total == 0 {
            0.0
        } else {
            self.stats.hits as f64 / total as f64
        }
    }

    // Private helper methods

    fn evict_lru(&mut self) -> WebPdfResult<()> {
        if let Some(lru_key) = self.access_order.first().cloned() {
            if let Some(entry) = self.entries.remove(&lru_key) {
                self.stats.memory_usage = self.stats.memory_usage.saturating_sub(entry.size_bytes);
                self.stats.evictions += 1;
                self.access_order.retain(|k| *k != lru_key);
            }
        }
        Ok(())
    }

    fn update_access_order(&mut self, key: K) {
        // Remove key from current position
        self.access_order.retain(|k| *k != key);
        // Add to end (most recently used)
        self.access_order.push(key);
    }
}

impl<K, V> TtlCache<K, V>
where
    K: Eq + Hash + Clone,
    V: Clone,
{
    /// Create a new TTL cache with default TTL
    pub fn new(default_ttl: Duration) -> Self {
        Self {
            entries: HashMap::new(),
            default_ttl,
            stats: CacheStats::default(),
        }
    }

    /// Get a value from the cache if it hasn't expired
    pub fn get(&mut self, key: &K) -> Option<V> {
        self.cleanup_expired();
        
        if let Some(entry) = self.entries.get(key) {
            if Instant::now() < entry.expires_at {
                self.stats.hits += 1;
                Some(entry.value.clone())
            } else {
                // Entry has expired, remove it
                self.entries.remove(key);
                self.stats.misses += 1;
                None
            }
        } else {
            self.stats.misses += 1;
            None
        }
    }

    /// Insert a value with default TTL
    pub fn insert(&mut self, key: K, value: V, size_bytes: usize) {
        self.insert_with_ttl(key, value, size_bytes, self.default_ttl);
    }

    /// Insert a value with custom TTL
    pub fn insert_with_ttl(&mut self, key: K, value: V, size_bytes: usize, ttl: Duration) {
        let expires_at = Instant::now() + ttl;
        
        let entry = TtlEntry {
            value,
            expires_at,
            size_bytes,
        };

        if let Some(old_entry) = self.entries.insert(key, entry) {
            self.stats.memory_usage = self.stats.memory_usage
                .saturating_add(size_bytes)
                .saturating_sub(old_entry.size_bytes);
        } else {
            self.stats.memory_usage += size_bytes;
        }

        if self.stats.memory_usage > self.stats.peak_memory_usage {
            self.stats.peak_memory_usage = self.stats.memory_usage;
        }
    }

    /// Remove expired entries
    pub fn cleanup_expired(&mut self) {
        let now = Instant::now();
        let mut to_remove = Vec::new();
        
        for (key, entry) in &self.entries {
            if now >= entry.expires_at {
                to_remove.push(key.clone());
            }
        }
        
        for key in to_remove {
            if let Some(entry) = self.entries.remove(&key) {
                self.stats.memory_usage = self.stats.memory_usage.saturating_sub(entry.size_bytes);
                self.stats.evictions += 1;
            }
        }
    }

    /// Clear all entries
    pub fn clear(&mut self) {
        self.entries.clear();
        self.stats.memory_usage = 0;
    }

    /// Get current cache size
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if cache is empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Get cache statistics
    pub fn stats(&self) -> &CacheStats {
        &self.stats
    }
}

impl CacheStats {
    /// Calculate hit ratio
    pub fn hit_ratio(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            0.0
        } else {
            self.hits as f64 / total as f64
        }
    }

    /// Reset all statistics
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Specialized cache for parsed documents
pub type DocumentCache = LruCache<String, crate::parser::ParsedDocument>;

/// Specialized cache for computed styles
pub type StyleCache = LruCache<String, HashMap<String, String>>;

/// Specialized cache for text measurements
pub type TextMeasurementCache = LruCache<String, (f32, f32)>; // (width, height)

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lru_cache_basic_operations() {
        let mut cache = LruCache::new(2);
        
        // Test insertion and retrieval
        cache.insert("key1".to_string(), "value1".to_string(), 10).unwrap();
        assert_eq!(cache.get(&"key1".to_string()), Some("value1".to_string()));
        assert_eq!(cache.len(), 1);
        
        // Test cache miss
        assert_eq!(cache.get(&"nonexistent".to_string()), None);
        
        // Test eviction
        cache.insert("key2".to_string(), "value2".to_string(), 10).unwrap();
        cache.insert("key3".to_string(), "value3".to_string(), 10).unwrap();
        
        // key1 should be evicted
        assert_eq!(cache.get(&"key1".to_string()), None);
        assert_eq!(cache.get(&"key2".to_string()), Some("value2".to_string()));
    }

    #[test]
    fn test_ttl_cache_expiration() {
        let mut cache = TtlCache::new(Duration::from_millis(100));
        
        cache.insert("key1".to_string(), "value1".to_string(), 10);
        assert_eq!(cache.get(&"key1".to_string()), Some("value1".to_string()));
        
        // Wait for expiration (in real code, you'd use a mock timer)
        std::thread::sleep(Duration::from_millis(150));
        assert_eq!(cache.get(&"key1".to_string()), None);
    }

    #[test]
    fn test_cache_statistics() {
        let mut cache = LruCache::new(10);
        
        // Test hit/miss counting
        cache.insert("key1".to_string(), "value1".to_string(), 10).unwrap();
        cache.get(&"key1".to_string()); // hit
        cache.get(&"nonexistent".to_string()); // miss
        
        let stats = cache.stats();
        assert_eq!(stats.hits, 1);
        assert_eq!(stats.misses, 1);
        assert_eq!(stats.hit_ratio(), 0.5);
    }

    #[test]
    fn test_memory_tracking() {
        let mut cache = LruCache::new(10);
        
        cache.insert("key1".to_string(), "value1".to_string(), 100).unwrap();
        cache.insert("key2".to_string(), "value2".to_string(), 200).unwrap();
        
        assert_eq!(cache.stats().memory_usage, 300);
        
        cache.remove(&"key1".to_string());
        assert_eq!(cache.stats().memory_usage, 200);
    }
}