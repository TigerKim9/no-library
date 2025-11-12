/// 검색 알고리즘 구현 모음

/// 선형 검색 (Linear Search)
/// 시간 복잡도: O(n)
/// 정렬되지 않은 배열에서 사용 가능
pub fn linear_search<T: PartialEq>(arr: &[T], target: &T) -> Option<usize> {
    for (index, item) in arr.iter().enumerate() {
        if item == target {
            return Some(index);
        }
    }
    None
}

/// 이진 검색 (Binary Search)
/// 시간 복잡도: O(log n)
/// 정렬된 배열에서만 사용 가능
pub fn binary_search<T: Ord>(arr: &[T], target: &T) -> Option<usize> {
    if arr.is_empty() {
        return None;
    }

    let mut left = 0;
    let mut right = arr.len() - 1;

    while left <= right {
        let mid = left + (right - left) / 2;

        if &arr[mid] == target {
            return Some(mid);
        } else if &arr[mid] < target {
            left = mid + 1;
        } else {
            if mid == 0 {
                break;
            }
            right = mid - 1;
        }
    }

    None
}

/// 재귀적 이진 검색
pub fn binary_search_recursive<T: Ord>(arr: &[T], target: &T) -> Option<usize> {
    binary_search_recursive_helper(arr, target, 0, arr.len())
}

fn binary_search_recursive_helper<T: Ord>(
    arr: &[T],
    target: &T,
    left: usize,
    right: usize,
) -> Option<usize> {
    if left >= right {
        return None;
    }

    let mid = left + (right - left) / 2;

    if &arr[mid] == target {
        Some(mid)
    } else if &arr[mid] < target {
        binary_search_recursive_helper(arr, target, mid + 1, right)
    } else {
        binary_search_recursive_helper(arr, target, left, mid)
    }
}

/// 점프 검색 (Jump Search)
/// 시간 복잡도: O(√n)
/// 정렬된 배열에서 사용 가능
pub fn jump_search<T: Ord>(arr: &[T], target: &T) -> Option<usize> {
    let len = arr.len();
    if len == 0 {
        return None;
    }

    let jump_size = (len as f64).sqrt() as usize;
    let mut prev = 0;
    let mut curr = jump_size;

    // 적절한 블록 찾기
    while curr < len && &arr[curr] < target {
        prev = curr;
        curr += jump_size;
    }

    // 블록 내에서 선형 검색
    for i in prev..curr.min(len) {
        if &arr[i] == target {
            return Some(i);
        }
    }

    None
}

/// 보간 검색 (Interpolation Search)
/// 시간 복잡도: O(log log n) 평균, O(n) 최악
/// 균등하게 분포된 정렬 배열에서 효율적
pub fn interpolation_search(arr: &[i32], target: i32) -> Option<usize> {
    if arr.is_empty() {
        return None;
    }

    let mut low = 0;
    let mut high = arr.len() - 1;

    while low <= high && target >= arr[low] && target <= arr[high] {
        if low == high {
            if arr[low] == target {
                return Some(low);
            }
            return None;
        }

        // 위치 추정
        let pos = low
            + ((target - arr[low]) as usize * (high - low))
                / (arr[high] - arr[low]) as usize;

        if arr[pos] == target {
            return Some(pos);
        }

        if arr[pos] < target {
            low = pos + 1;
        } else {
            if pos == 0 {
                break;
            }
            high = pos - 1;
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linear_search() {
        let arr = vec![64, 34, 25, 12, 22, 11, 90];
        assert_eq!(linear_search(&arr, &25), Some(2));
        assert_eq!(linear_search(&arr, &100), None);
    }

    #[test]
    fn test_binary_search() {
        let arr = vec![11, 12, 22, 25, 34, 64, 90];
        assert_eq!(binary_search(&arr, &25), Some(3));
        assert_eq!(binary_search(&arr, &100), None);
    }

    #[test]
    fn test_binary_search_recursive() {
        let arr = vec![11, 12, 22, 25, 34, 64, 90];
        assert_eq!(binary_search_recursive(&arr, &25), Some(3));
        assert_eq!(binary_search_recursive(&arr, &100), None);
    }

    #[test]
    fn test_jump_search() {
        let arr = vec![11, 12, 22, 25, 34, 64, 90];
        assert_eq!(jump_search(&arr, &25), Some(3));
        assert_eq!(jump_search(&arr, &100), None);
    }

    #[test]
    fn test_interpolation_search() {
        let arr = vec![11, 12, 22, 25, 34, 64, 90];
        assert_eq!(interpolation_search(&arr, 25), Some(3));
        assert_eq!(interpolation_search(&arr, 100), None);
    }
}
