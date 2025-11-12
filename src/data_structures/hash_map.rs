/// 해시맵 구현 (간단한 버전)
///
/// 체이닝 방식으로 충돌을 해결합니다.
/// 실제 std::collections::HashMap은 더 복잡한 최적화가 적용되어 있습니다.

use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;

const INITIAL_CAPACITY: usize = 16;
const LOAD_FACTOR: f64 = 0.75;

struct Entry<K, V> {
    key: K,
    value: V,
    next: Option<Box<Entry<K, V>>>,
}

pub struct HashMap<K, V> {
    buckets: Vec<Option<Box<Entry<K, V>>>>,
    size: usize,
}

impl<K: Hash + Eq, V> HashMap<K, V> {
    /// 새로운 빈 해시맵을 생성합니다.
    pub fn new() -> Self {
        let mut buckets = Vec::with_capacity(INITIAL_CAPACITY);
        for _ in 0..INITIAL_CAPACITY {
            buckets.push(None);
        }
        HashMap {
            buckets,
            size: 0,
        }
    }

    /// 지정된 용량으로 해시맵을 생성합니다.
    pub fn with_capacity(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        let mut buckets = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buckets.push(None);
        }
        HashMap {
            buckets,
            size: 0,
        }
    }

    /// 키의 해시값을 계산합니다.
    fn hash(&self, key: &K) -> usize {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        (hasher.finish() as usize) % self.buckets.len()
    }

    /// 키-값 쌍을 삽입합니다.
    /// 이미 키가 존재하면 값을 업데이트하고 이전 값을 반환합니다.
    /// 시간 복잡도: 평균 O(1), 최악 O(n)
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if self.size as f64 / self.buckets.len() as f64 > LOAD_FACTOR {
            self.resize();
        }

        let index = self.hash(&key);
        let bucket = &mut self.buckets[index];

        // 기존 키가 있는지 확인
        let mut current = bucket;
        while let Some(entry) = current {
            if entry.key == key {
                // 키가 이미 존재하면 값 업데이트
                let old_value = std::mem::replace(&mut entry.value, value);
                return Some(old_value);
            }
            current = &mut entry.next;
        }

        // 새로운 엔트리 추가
        let new_entry = Box::new(Entry {
            key,
            value,
            next: self.buckets[index].take(),
        });
        self.buckets[index] = Some(new_entry);
        self.size += 1;
        None
    }

    /// 키에 해당하는 값을 가져옵니다.
    /// 시간 복잡도: 평균 O(1), 최악 O(n)
    pub fn get(&self, key: &K) -> Option<&V> {
        let index = self.hash(key);
        let mut current = &self.buckets[index];

        while let Some(entry) = current {
            if entry.key == *key {
                return Some(&entry.value);
            }
            current = &entry.next;
        }

        None
    }

    /// 키에 해당하는 값을 가변 참조로 가져옵니다.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let index = self.hash(key);
        let mut current = &mut self.buckets[index];

        while let Some(entry) = current {
            if entry.key == *key {
                return Some(&mut entry.value);
            }
            current = &mut entry.next;
        }

        None
    }

    /// 키에 해당하는 엔트리를 제거하고 값을 반환합니다.
    /// 시간 복잡도: 평균 O(1), 최악 O(n)
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let index = self.hash(key);
        let bucket = &mut self.buckets[index];

        let mut current = bucket;
        loop {
            match current.take() {
                None => return None,
                Some(mut entry) => {
                    if entry.key == *key {
                        *current = entry.next.take();
                        self.size -= 1;
                        return Some(entry.value);
                    } else {
                        *current = Some(entry);
                        if let Some(e) = current {
                            current = &mut e.next;
                        }
                    }
                }
            }
        }
    }

    /// 키가 존재하는지 확인합니다.
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// 해시맵의 크기를 반환합니다.
    pub fn len(&self) -> usize {
        self.size
    }

    /// 해시맵이 비어있는지 확인합니다.
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// 해시맵을 비웁니다.
    pub fn clear(&mut self) {
        let mut buckets = Vec::with_capacity(INITIAL_CAPACITY);
        for _ in 0..INITIAL_CAPACITY {
            buckets.push(None);
        }
        self.buckets = buckets;
        self.size = 0;
    }

    /// 해시맵의 용량을 두 배로 늘립니다.
    fn resize(&mut self) {
        let new_capacity = self.buckets.len() * 2;
        let mut new_buckets = Vec::with_capacity(new_capacity);
        for _ in 0..new_capacity {
            new_buckets.push(None);
        }
        let old_buckets = std::mem::replace(&mut self.buckets, new_buckets);
        self.size = 0;

        for bucket in old_buckets {
            let mut current = bucket;
            while let Some(mut entry) = current {
                current = entry.next.take();
                self.insert(entry.key, entry.value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_and_get() {
        let mut map = HashMap::new();

        map.insert("key1", 100);
        map.insert("key2", 200);
        map.insert("key3", 300);

        assert_eq!(map.get(&"key1"), Some(&100));
        assert_eq!(map.get(&"key2"), Some(&200));
        assert_eq!(map.get(&"key3"), Some(&300));
        assert_eq!(map.get(&"key4"), None);
    }

    #[test]
    fn test_update() {
        let mut map = HashMap::new();

        map.insert("key1", 100);
        assert_eq!(map.insert("key1", 999), Some(100));
        assert_eq!(map.get(&"key1"), Some(&999));
    }

    #[test]
    fn test_remove() {
        let mut map = HashMap::new();

        map.insert("key1", 100);
        map.insert("key2", 200);

        assert_eq!(map.remove(&"key1"), Some(100));
        assert_eq!(map.get(&"key1"), None);
        assert_eq!(map.len(), 1);
    }
}
