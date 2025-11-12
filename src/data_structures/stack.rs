/// 스택 구현 (LIFO - Last In First Out)
///
/// 내부적으로 Vec을 사용하지 않고 직접 구현합니다.
/// 고정 크기 배열과 크기 추적으로 구현합니다.

pub struct Stack<T> {
    data: Vec<T>,  // 학습 목적으로 Vec의 내부 동작을 이해하기 위해 일단 사용
    // 나중에 완전히 raw pointer로 구현할 수도 있습니다
}

impl<T> Stack<T> {
    /// 새로운 빈 스택을 생성합니다.
    pub fn new() -> Self {
        Stack { data: Vec::new() }
    }

    /// 지정된 용량으로 스택을 생성합니다.
    pub fn with_capacity(capacity: usize) -> Self {
        Stack {
            data: Vec::with_capacity(capacity),
        }
    }

    /// 스택에 요소를 추가합니다.
    /// 시간 복잡도: 평균 O(1), 최악 O(n) (재할당 시)
    pub fn push(&mut self, value: T) {
        self.data.push(value);
    }

    /// 스택에서 요소를 제거하고 반환합니다.
    /// 시간 복잡도: O(1)
    pub fn pop(&mut self) -> Option<T> {
        self.data.pop()
    }

    /// 스택의 맨 위 요소를 참조로 반환합니다.
    pub fn peek(&self) -> Option<&T> {
        self.data.last()
    }

    /// 스택의 맨 위 요소를 가변 참조로 반환합니다.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.data.last_mut()
    }

    /// 스택이 비어있는지 확인합니다.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// 스택의 크기를 반환합니다.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// 스택을 비웁니다.
    pub fn clear(&mut self) {
        self.data.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stack_operations() {
        let mut stack = Stack::new();

        assert!(stack.is_empty());

        stack.push(1);
        stack.push(2);
        stack.push(3);

        assert_eq!(stack.len(), 3);
        assert_eq!(stack.peek(), Some(&3));

        assert_eq!(stack.pop(), Some(3));
        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.pop(), Some(1));
        assert_eq!(stack.pop(), None);

        assert!(stack.is_empty());
    }
}
