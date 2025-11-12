/// 정렬 알고리즘 구현 모음

/// 버블 정렬 (Bubble Sort)
/// 시간 복잡도: O(n²)
/// 공간 복잡도: O(1)
/// 안정 정렬
pub fn bubble_sort<T: Ord>(arr: &mut [T]) {
    let len = arr.len();
    for i in 0..len {
        let mut swapped = false;
        for j in 0..len - i - 1 {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
                swapped = true;
            }
        }
        // 최적화: 스왑이 없으면 이미 정렬된 것
        if !swapped {
            break;
        }
    }
}

/// 선택 정렬 (Selection Sort)
/// 시간 복잡도: O(n²)
/// 공간 복잡도: O(1)
/// 불안정 정렬
pub fn selection_sort<T: Ord>(arr: &mut [T]) {
    let len = arr.len();
    for i in 0..len {
        let mut min_idx = i;
        for j in (i + 1)..len {
            if arr[j] < arr[min_idx] {
                min_idx = j;
            }
        }
        if min_idx != i {
            arr.swap(i, min_idx);
        }
    }
}

/// 삽입 정렬 (Insertion Sort)
/// 시간 복잡도: O(n²) 평균, O(n) 최선
/// 공간 복잡도: O(1)
/// 안정 정렬
pub fn insertion_sort<T: Ord>(arr: &mut [T]) {
    for i in 1..arr.len() {
        let mut j = i;
        while j > 0 && arr[j - 1] > arr[j] {
            arr.swap(j - 1, j);
            j -= 1;
        }
    }
}

/// 퀵 정렬 (Quick Sort)
/// 시간 복잡도: O(n log n) 평균, O(n²) 최악
/// 공간 복잡도: O(log n) - 재귀 호출 스택
/// 불안정 정렬
pub fn quick_sort<T: Ord>(arr: &mut [T]) {
    if arr.len() <= 1 {
        return;
    }
    quick_sort_helper(arr, 0, arr.len() - 1);
}

fn quick_sort_helper<T: Ord>(arr: &mut [T], low: usize, high: usize) {
    if low < high {
        let pivot = partition(arr, low, high);
        if pivot > 0 {
            quick_sort_helper(arr, low, pivot - 1);
        }
        quick_sort_helper(arr, pivot + 1, high);
    }
}

fn partition<T: Ord>(arr: &mut [T], low: usize, high: usize) -> usize {
    let pivot_idx = high;
    let mut i = low;

    for j in low..high {
        if arr[j] <= arr[pivot_idx] {
            arr.swap(i, j);
            i += 1;
        }
    }
    arr.swap(i, pivot_idx);
    i
}

/// 병합 정렬 (Merge Sort)
/// 시간 복잡도: O(n log n)
/// 공간 복잡도: O(n)
/// 안정 정렬
pub fn merge_sort<T: Ord + Clone>(arr: &mut [T]) {
    let len = arr.len();
    if len <= 1 {
        return;
    }

    let mid = len / 2;
    merge_sort(&mut arr[..mid]);
    merge_sort(&mut arr[mid..]);

    let mut merged = Vec::with_capacity(len);
    merge(&arr[..mid], &arr[mid..], &mut merged);

    for (i, item) in merged.into_iter().enumerate() {
        arr[i] = item;
    }
}

fn merge<T: Ord + Clone>(left: &[T], right: &[T], result: &mut Vec<T>) {
    let mut i = 0;
    let mut j = 0;

    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            result.push(left[i].clone());
            i += 1;
        } else {
            result.push(right[j].clone());
            j += 1;
        }
    }

    while i < left.len() {
        result.push(left[i].clone());
        i += 1;
    }

    while j < right.len() {
        result.push(right[j].clone());
        j += 1;
    }
}

/// 힙 정렬 (Heap Sort)
/// 시간 복잡도: O(n log n)
/// 공간 복잡도: O(1)
/// 불안정 정렬
pub fn heap_sort<T: Ord>(arr: &mut [T]) {
    let len = arr.len();

    // 힙 구성
    for i in (0..len / 2).rev() {
        heapify(arr, len, i);
    }

    // 하나씩 추출
    for i in (1..len).rev() {
        arr.swap(0, i);
        heapify(arr, i, 0);
    }
}

fn heapify<T: Ord>(arr: &mut [T], heap_size: usize, root: usize) {
    let mut largest = root;
    let left = 2 * root + 1;
    let right = 2 * root + 2;

    if left < heap_size && arr[left] > arr[largest] {
        largest = left;
    }

    if right < heap_size && arr[right] > arr[largest] {
        largest = right;
    }

    if largest != root {
        arr.swap(root, largest);
        heapify(arr, heap_size, largest);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_sorted<T: Ord>(arr: &[T]) -> bool {
        arr.windows(2).all(|w| w[0] <= w[1])
    }

    #[test]
    fn test_bubble_sort() {
        let mut arr = vec![64, 34, 25, 12, 22, 11, 90];
        bubble_sort(&mut arr);
        assert!(is_sorted(&arr));
        assert_eq!(arr, vec![11, 12, 22, 25, 34, 64, 90]);
    }

    #[test]
    fn test_selection_sort() {
        let mut arr = vec![64, 34, 25, 12, 22, 11, 90];
        selection_sort(&mut arr);
        assert!(is_sorted(&arr));
    }

    #[test]
    fn test_insertion_sort() {
        let mut arr = vec![64, 34, 25, 12, 22, 11, 90];
        insertion_sort(&mut arr);
        assert!(is_sorted(&arr));
    }

    #[test]
    fn test_quick_sort() {
        let mut arr = vec![64, 34, 25, 12, 22, 11, 90];
        quick_sort(&mut arr);
        assert!(is_sorted(&arr));
    }

    #[test]
    fn test_merge_sort() {
        let mut arr = vec![64, 34, 25, 12, 22, 11, 90];
        merge_sort(&mut arr);
        assert!(is_sorted(&arr));
    }

    #[test]
    fn test_heap_sort() {
        let mut arr = vec![64, 34, 25, 12, 22, 11, 90];
        heap_sort(&mut arr);
        assert!(is_sorted(&arr));
    }
}
