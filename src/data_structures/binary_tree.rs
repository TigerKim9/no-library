/// 이진 탐색 트리 (Binary Search Tree) 구현
///
/// 왼쪽 서브트리의 모든 값은 부모보다 작고,
/// 오른쪽 서브트리의 모든 값은 부모보다 큽니다.

type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    data: T,
    left: Link<T>,
    right: Link<T>,
}

pub struct BinaryTree<T: Ord> {
    root: Link<T>,
    size: usize,
}

impl<T: Ord> BinaryTree<T> {
    /// 새로운 빈 이진 탐색 트리를 생성합니다.
    pub fn new() -> Self {
        BinaryTree {
            root: None,
            size: 0,
        }
    }

    /// 트리에 값을 삽입합니다.
    /// 시간 복잡도: 평균 O(log n), 최악 O(n)
    pub fn insert(&mut self, data: T) {
        if Self::insert_recursive(&mut self.root, data) {
            self.size += 1;
        }
    }

    fn insert_recursive(node: &mut Link<T>, data: T) -> bool {
        match node {
            None => {
                *node = Some(Box::new(Node {
                    data,
                    left: None,
                    right: None,
                }));
                true
            }
            Some(n) => {
                if data < n.data {
                    Self::insert_recursive(&mut n.left, data)
                } else if data > n.data {
                    Self::insert_recursive(&mut n.right, data)
                } else {
                    // 중복 값은 삽입하지 않음
                    false
                }
            }
        }
    }

    /// 트리에서 값을 검색합니다.
    /// 시간 복잡도: 평균 O(log n), 최악 O(n)
    pub fn search(&self, data: &T) -> bool {
        self.search_recursive(&self.root, data)
    }

    fn search_recursive(&self, node: &Link<T>, data: &T) -> bool {
        match node {
            None => false,
            Some(n) => {
                if data == &n.data {
                    true
                } else if data < &n.data {
                    self.search_recursive(&n.left, data)
                } else {
                    self.search_recursive(&n.right, data)
                }
            }
        }
    }

    /// 트리의 크기를 반환합니다.
    pub fn len(&self) -> usize {
        self.size
    }

    /// 트리가 비어있는지 확인합니다.
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// 중위 순회 (In-order traversal)로 값들을 벡터에 담아 반환합니다.
    /// 정렬된 순서로 반환됩니다.
    pub fn inorder(&self) -> Vec<&T> {
        let mut result = Vec::new();
        self.inorder_recursive(&self.root, &mut result);
        result
    }

    fn inorder_recursive<'a>(&'a self, node: &'a Link<T>, result: &mut Vec<&'a T>) {
        if let Some(n) = node {
            self.inorder_recursive(&n.left, result);
            result.push(&n.data);
            self.inorder_recursive(&n.right, result);
        }
    }

    /// 전위 순회 (Pre-order traversal)
    pub fn preorder(&self) -> Vec<&T> {
        let mut result = Vec::new();
        self.preorder_recursive(&self.root, &mut result);
        result
    }

    fn preorder_recursive<'a>(&'a self, node: &'a Link<T>, result: &mut Vec<&'a T>) {
        if let Some(n) = node {
            result.push(&n.data);
            self.preorder_recursive(&n.left, result);
            self.preorder_recursive(&n.right, result);
        }
    }

    /// 후위 순회 (Post-order traversal)
    pub fn postorder(&self) -> Vec<&T> {
        let mut result = Vec::new();
        self.postorder_recursive(&self.root, &mut result);
        result
    }

    fn postorder_recursive<'a>(&'a self, node: &'a Link<T>, result: &mut Vec<&'a T>) {
        if let Some(n) = node {
            self.postorder_recursive(&n.left, result);
            self.postorder_recursive(&n.right, result);
            result.push(&n.data);
        }
    }

    /// 트리의 높이를 계산합니다.
    pub fn height(&self) -> usize {
        self.height_recursive(&self.root)
    }

    fn height_recursive(&self, node: &Link<T>) -> usize {
        match node {
            None => 0,
            Some(n) => {
                let left_height = self.height_recursive(&n.left);
                let right_height = self.height_recursive(&n.right);
                1 + left_height.max(right_height)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_and_search() {
        let mut tree = BinaryTree::new();

        tree.insert(5);
        tree.insert(3);
        tree.insert(7);
        tree.insert(1);
        tree.insert(9);

        assert_eq!(tree.len(), 5);
        assert!(tree.search(&5));
        assert!(tree.search(&3));
        assert!(tree.search(&7));
        assert!(!tree.search(&10));
    }

    #[test]
    fn test_traversals() {
        let mut tree = BinaryTree::new();

        tree.insert(5);
        tree.insert(3);
        tree.insert(7);
        tree.insert(1);
        tree.insert(9);

        let inorder = tree.inorder();
        assert_eq!(inorder, vec![&1, &3, &5, &7, &9]);

        let preorder = tree.preorder();
        assert_eq!(preorder, vec![&5, &3, &1, &7, &9]);
    }
}
