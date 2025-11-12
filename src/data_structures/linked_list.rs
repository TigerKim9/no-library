/// 단방향 링크드 리스트 구현
///
/// 이 구현은 Box를 사용하여 힙에 노드를 할당합니다.
/// Option을 사용하여 다음 노드가 있는지 여부를 표현합니다.

type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    data: T,
    next: Link<T>,
}

pub struct LinkedList<T> {
    head: Link<T>,
    size: usize,
}

impl<T> LinkedList<T> {
    /// 새로운 빈 링크드 리스트를 생성합니다.
    pub fn new() -> Self {
        LinkedList {
            head: None,
            size: 0,
        }
    }

    /// 리스트의 맨 앞에 요소를 추가합니다.
    /// 시간 복잡도: O(1)
    pub fn push_front(&mut self, data: T) {
        let new_node = Box::new(Node {
            data,
            next: self.head.take(),
        });
        self.head = Some(new_node);
        self.size += 1;
    }

    /// 리스트의 맨 앞에서 요소를 제거하고 반환합니다.
    /// 시간 복잡도: O(1)
    pub fn pop_front(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            self.size -= 1;
            node.data
        })
    }

    /// 리스트의 크기를 반환합니다.
    pub fn len(&self) -> usize {
        self.size
    }

    /// 리스트가 비어있는지 확인합니다.
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// 리스트의 맨 앞 요소를 참조로 반환합니다.
    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.data)
    }

    /// 리스트의 맨 앞 요소를 가변 참조로 반환합니다.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|node| &mut node.data)
    }
}

impl<T> Drop for LinkedList<T> {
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
    fn test_push_pop() {
        let mut list = LinkedList::new();
        list.push_front(1);
        list.push_front(2);
        list.push_front(3);

        assert_eq!(list.pop_front(), Some(3));
        assert_eq!(list.pop_front(), Some(2));
        assert_eq!(list.pop_front(), Some(1));
        assert_eq!(list.pop_front(), None);
    }

    #[test]
    fn test_peek() {
        let mut list = LinkedList::new();
        assert_eq!(list.peek(), None);

        list.push_front(1);
        assert_eq!(list.peek(), Some(&1));

        list.push_front(2);
        assert_eq!(list.peek(), Some(&2));
    }
}
