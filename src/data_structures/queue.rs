/// 큐 구현 (FIFO - First In First Out)
///
/// 링크드 리스트 기반으로 구현하여 O(1) enqueue와 dequeue를 지원합니다.

type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    data: T,
    next: Link<T>,
}

pub struct Queue<T> {
    head: Link<T>,
    tail: *mut Node<T>,  // raw pointer를 사용하여 tail 추적
    size: usize,
}

impl<T> Queue<T> {
    /// 새로운 빈 큐를 생성합니다.
    pub fn new() -> Self {
        Queue {
            head: None,
            tail: std::ptr::null_mut(),
            size: 0,
        }
    }

    /// 큐의 뒤에 요소를 추가합니다.
    /// 시간 복잡도: O(1)
    pub fn enqueue(&mut self, data: T) {
        let mut new_node = Box::new(Node {
            data,
            next: None,
        });

        let raw_node = &mut *new_node as *mut Node<T>;

        if self.tail.is_null() {
            // 큐가 비어있는 경우
            self.head = Some(new_node);
        } else {
            // tail의 next를 새 노드로 설정
            unsafe {
                (*self.tail).next = Some(new_node);
            }
        }

        self.tail = raw_node;
        self.size += 1;
    }

    /// 큐의 앞에서 요소를 제거하고 반환합니다.
    /// 시간 복잡도: O(1)
    pub fn dequeue(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;

            if self.head.is_none() {
                self.tail = std::ptr::null_mut();
            }

            self.size -= 1;
            node.data
        })
    }

    /// 큐의 앞 요소를 참조로 반환합니다.
    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.data)
    }

    /// 큐의 크기를 반환합니다.
    pub fn len(&self) -> usize {
        self.size
    }

    /// 큐가 비어있는지 확인합니다.
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
}

impl<T> Drop for Queue<T> {
    fn drop(&mut self) {
        let mut current = self.head.take();
        while let Some(mut node) = current {
            current = node.next.take();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_queue_operations() {
        let mut queue = Queue::new();

        assert!(queue.is_empty());

        queue.enqueue(1);
        queue.enqueue(2);
        queue.enqueue(3);

        assert_eq!(queue.len(), 3);
        assert_eq!(queue.peek(), Some(&1));

        assert_eq!(queue.dequeue(), Some(1));
        assert_eq!(queue.dequeue(), Some(2));
        assert_eq!(queue.dequeue(), Some(3));
        assert_eq!(queue.dequeue(), None);

        assert!(queue.is_empty());
    }
}
