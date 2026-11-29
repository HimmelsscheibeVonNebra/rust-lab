use std::time::Duration;

/// 최근 `cap`개만 기억하는 목록 (9주차 제네릭).
#[derive(Debug, Clone)]
pub struct Recent<T> {
    items: Vec<T>,
    cap: usize,
}

impl<T> Recent<T> {
    pub fn new(cap: usize) -> Self {
        Recent { items: Vec::new(), cap }
    }

    pub fn push(&mut self, item: T) {
        if self.items.len() == self.cap {
            self.items.remove(0);
        }
        self.items.push(item);
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter()
    }
}

/// 특정 타입에만 있는 메서드.
impl Recent<Duration> {
    pub fn average(&self) -> Option<Duration> {
        if self.items.is_empty() {
            return None;
        }
        let total: Duration = self.items.iter().sum();
        Some(total / self.items.len() as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_latest() {
        let mut r = Recent::new(2);
        r.push("a".to_string());
        r.push("b".to_string());
        r.push("c".to_string());
        assert_eq!(r.iter().cloned().collect::<Vec<_>>(), vec!["b", "c"]);
    }

    #[test]
    fn average_of_durations() {
        let mut r = Recent::new(10);
        assert_eq!(r.average(), None);
        r.push(Duration::from_millis(10));
        r.push(Duration::from_millis(30));
        assert_eq!(r.average(), Some(Duration::from_millis(20)));
    }
}
