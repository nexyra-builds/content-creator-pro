//! CC-43, CC-44, CC-45. Ephemeral derived data only. Anonymous private
//! mappings avoid unsafe lifetime assumptions about an editable media file.
use lru::LruCache;
use memmap2::MmapMut;

struct Record {
    data: MmapMut,
    charge: usize,
}

/// CC-45. Single-owner scratch storage. The borrowed slice from get keeps
/// the record pinned for its entire use. Keep this object on a worker.
pub struct Cache {
    records: LruCache<Box<str>, Record>,
    budget: usize,
    used: usize,
}

impl Cache {
    /// CC-45. Set an upper byte target. Reserve no address space until a write.
    /// A zero-byte budget cleanly disables all insertions.
    pub fn new(limit_bytes: usize) -> Result<Self, String> {
        Ok(Self {
            records: LruCache::unbounded(),
            budget: limit_bytes,
            used: 0,
        })
    }

    /// CC-45. Charge the actual payload rounded up to a conservative 64 KiB
    /// mapping granularity plus key and estimated container overhead. This
    /// measures the cache budget, not the host's live resident set.
    fn charge(key: &str, bytes: usize) -> Option<usize> {
        bytes
            .checked_next_multiple_of(65536)?
            .checked_add(key.len())?
            .checked_add(256)
    }

    pub fn used_bytes(&self) -> usize {
        self.used
    }
    pub fn limit_bytes(&self) -> usize {
        self.budget
    }
    pub fn len(&self) -> usize {
        self.records.len()
    }
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// CC-44. Refresh recency on read without cloning payloads.
    pub fn get(&mut self, key: &str) -> Option<&[u8]> {
        self.records.get(key).map(|r| &r.data[..])
    }

    /// CC-45. Shrink immediately on pressure or a user budget change.
    pub fn resize(&mut self, limit_bytes: usize) {
        self.budget = limit_bytes;
        self.trim(limit_bytes);
    }

    fn trim(&mut self, target: usize) {
        while self.used > target {
            let Some((_, old)) = self.records.pop_lru() else {
                break;
            };
            self.used -= old.charge;
        }
    }

    /// CC-43, CC-45. The key must include source revision and analysis
    /// parameters. Evict before mapping to avoid transient oversubscription.
    /// On pressure a miss is recoverable by recomputing from the source.
    pub fn put(&mut self, key: &str, value: &[u8]) -> bool {
        let Some(charge) = Self::charge(key, value.len()) else {
            return false;
        };
        if key.is_empty() || value.is_empty() || charge > self.budget {
            return false;
        }
        if let Some(existing) = self.records.get_mut(key)
            && existing.data.len() == value.len()
        {
            existing.data.copy_from_slice(value);
            return true;
        }
        if let Some(existing) = self.records.pop(key) {
            self.used -= existing.charge;
        }
        // CC-44.06 / CC-45.01. Recycle a matching evicted mapping for
        // fixed-size pages. No borrowed reader survives this exclusive
        // access. Keep the LRU order and account for the new key length.
        let mut recycled = None;
        while self.used > self.budget - charge {
            let Some((_, old)) = self.records.pop_lru() else {
                return false;
            };
            self.used -= old.charge;
            if recycled.is_none() && old.data.len() == value.len() {
                recycled = Some(old.data);
            }
        }
        let mut data = match recycled {
            Some(mapping) => mapping,
            None => match MmapMut::map_anon(value.len()) {
                Ok(mapping) => mapping,
                Err(_) => return false,
            },
        };
        data.copy_from_slice(value);
        self.records.put(key.into(), Record { data, charge });
        self.used += charge;
        true
    }
}
