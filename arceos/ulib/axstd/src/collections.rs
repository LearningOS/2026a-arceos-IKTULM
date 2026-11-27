//! Collection types available to applications built with `axstd`.

pub use alloc::collections::*;

mod hash_map {
    use alloc::vec::Vec;
    use core::hash::{Hash, Hasher};

    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
    const INITIAL_BUCKETS: usize = 32;

    struct FnvHasher(u64);

    impl FnvHasher {
        fn new() -> Self {
            Self(FNV_OFFSET)
        }
    }

    impl Hasher for FnvHasher {
        fn write(&mut self, bytes: &[u8]) {
            for &byte in bytes {
                self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
            }
        }

        fn finish(&self) -> u64 {
            self.0
        }
    }

    /// A compact hash map backed by separate chaining.
    pub struct HashMap<K, V> {
        buckets: Vec<Vec<(K, V)>>,
        len: usize,
    }

    impl<K, V> HashMap<K, V> {
        pub fn new() -> Self {
            Self {
                buckets: (0..INITIAL_BUCKETS).map(|_| Vec::new()).collect(),
                len: 0,
            }
        }

        fn index(&self, key: &K) -> usize
        where
            K: Hash,
        {
            Self::bucket_index(key, self.buckets.len())
        }

        fn bucket_index(key: &K, bucket_count: usize) -> usize
        where
            K: Hash,
        {
            let mut hasher = FnvHasher::new();
            key.hash(&mut hasher);
            (hasher.finish() as usize) % bucket_count
        }

        fn resize(&mut self)
        where
            K: Hash,
        {
            let new_len = self.buckets.len() * 2;
            let old_buckets = core::mem::take(&mut self.buckets);
            self.buckets = (0..new_len).map(|_| Vec::new()).collect();
            for bucket in old_buckets {
                for (key, value) in bucket {
                    let index = Self::bucket_index(&key, new_len);
                    self.buckets[index].push((key, value));
                }
            }
        }

        pub fn insert(&mut self, key: K, value: V) -> Option<V>
        where
            K: Hash + Eq,
        {
            if self.len >= self.buckets.len() * 4 {
                self.resize();
            }
            let index = self.index(&key);
            for (old_key, old_value) in &mut self.buckets[index] {
                if old_key == &key {
                    return Some(core::mem::replace(old_value, value));
                }
            }
            self.buckets[index].push((key, value));
            self.len += 1;
            None
        }

        pub fn get(&self, key: &K) -> Option<&V>
        where
            K: Hash + Eq,
        {
            let index = self.index(key);
            self.buckets[index]
                .iter()
                .find_map(|(stored_key, value)| (stored_key == key).then_some(value))
        }

        pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
            self.buckets
                .iter()
                .flat_map(|bucket| bucket.iter().map(|(key, value)| (key, value)))
        }

        pub fn len(&self) -> usize {
            self.len
        }

        pub fn is_empty(&self) -> bool {
            self.len == 0
        }
    }

    impl<K, V> Default for HashMap<K, V> {
        fn default() -> Self {
            Self::new()
        }
    }
}

pub use hash_map::HashMap;
