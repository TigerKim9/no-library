/// 그래프 알고리즘 구현

use std::collections::VecDeque;

/// 인접 리스트로 표현된 그래프
pub struct Graph {
    adj_list: Vec<Vec<usize>>,
}

impl Graph {
    /// 새로운 그래프를 생성합니다.
    pub fn new(vertices: usize) -> Self {
        Graph {
            adj_list: vec![Vec::new(); vertices],
        }
    }

    /// 간선을 추가합니다 (방향 그래프).
    pub fn add_edge(&mut self, from: usize, to: usize) {
        self.adj_list[from].push(to);
    }

    /// 간선을 추가합니다 (무방향 그래프).
    pub fn add_edge_undirected(&mut self, u: usize, v: usize) {
        self.adj_list[u].push(v);
        self.adj_list[v].push(u);
    }

    /// 정점의 수를 반환합니다.
    pub fn vertices(&self) -> usize {
        self.adj_list.len()
    }

    /// 깊이 우선 탐색 (DFS - Depth First Search)
    /// 시간 복잡도: O(V + E)
    pub fn dfs(&self, start: usize) -> Vec<usize> {
        let mut visited = vec![false; self.vertices()];
        let mut result = Vec::new();
        self.dfs_helper(start, &mut visited, &mut result);
        result
    }

    fn dfs_helper(&self, vertex: usize, visited: &mut [bool], result: &mut Vec<usize>) {
        visited[vertex] = true;
        result.push(vertex);

        for &neighbor in &self.adj_list[vertex] {
            if !visited[neighbor] {
                self.dfs_helper(neighbor, visited, result);
            }
        }
    }

    /// 반복적 DFS (스택 사용)
    pub fn dfs_iterative(&self, start: usize) -> Vec<usize> {
        let mut visited = vec![false; self.vertices()];
        let mut result = Vec::new();
        let mut stack = vec![start];

        while let Some(vertex) = stack.pop() {
            if !visited[vertex] {
                visited[vertex] = true;
                result.push(vertex);

                // 역순으로 추가하여 작은 번호부터 방문
                for &neighbor in self.adj_list[vertex].iter().rev() {
                    if !visited[neighbor] {
                        stack.push(neighbor);
                    }
                }
            }
        }

        result
    }

    /// 너비 우선 탐색 (BFS - Breadth First Search)
    /// 시간 복잡도: O(V + E)
    pub fn bfs(&self, start: usize) -> Vec<usize> {
        let mut visited = vec![false; self.vertices()];
        let mut result = Vec::new();
        let mut queue = VecDeque::new();

        visited[start] = true;
        queue.push_back(start);

        while let Some(vertex) = queue.pop_front() {
            result.push(vertex);

            for &neighbor in &self.adj_list[vertex] {
                if !visited[neighbor] {
                    visited[neighbor] = true;
                    queue.push_back(neighbor);
                }
            }
        }

        result
    }

    /// 사이클 감지 (방향 그래프)
    pub fn has_cycle(&self) -> bool {
        let mut visited = vec![false; self.vertices()];
        let mut rec_stack = vec![false; self.vertices()];

        for v in 0..self.vertices() {
            if !visited[v] && self.has_cycle_helper(v, &mut visited, &mut rec_stack) {
                return true;
            }
        }

        false
    }

    fn has_cycle_helper(
        &self,
        vertex: usize,
        visited: &mut [bool],
        rec_stack: &mut [bool],
    ) -> bool {
        visited[vertex] = true;
        rec_stack[vertex] = true;

        for &neighbor in &self.adj_list[vertex] {
            if !visited[neighbor] {
                if self.has_cycle_helper(neighbor, visited, rec_stack) {
                    return true;
                }
            } else if rec_stack[neighbor] {
                return true;
            }
        }

        rec_stack[vertex] = false;
        false
    }

    /// 위상 정렬 (Topological Sort)
    /// DAG(방향 비순환 그래프)에서만 작동
    pub fn topological_sort(&self) -> Option<Vec<usize>> {
        if self.has_cycle() {
            return None;
        }

        let mut visited = vec![false; self.vertices()];
        let mut stack = Vec::new();

        for v in 0..self.vertices() {
            if !visited[v] {
                self.topological_sort_helper(v, &mut visited, &mut stack);
            }
        }

        stack.reverse();
        Some(stack)
    }

    fn topological_sort_helper(&self, vertex: usize, visited: &mut [bool], stack: &mut Vec<usize>) {
        visited[vertex] = true;

        for &neighbor in &self.adj_list[vertex] {
            if !visited[neighbor] {
                self.topological_sort_helper(neighbor, visited, stack);
            }
        }

        stack.push(vertex);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dfs() {
        let mut graph = Graph::new(5);
        graph.add_edge(0, 1);
        graph.add_edge(0, 2);
        graph.add_edge(1, 3);
        graph.add_edge(2, 4);

        let result = graph.dfs(0);
        assert_eq!(result.len(), 5);
        assert_eq!(result[0], 0);
    }

    #[test]
    fn test_bfs() {
        let mut graph = Graph::new(5);
        graph.add_edge(0, 1);
        graph.add_edge(0, 2);
        graph.add_edge(1, 3);
        graph.add_edge(2, 4);

        let result = graph.bfs(0);
        assert_eq!(result, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn test_cycle_detection() {
        let mut graph = Graph::new(3);
        graph.add_edge(0, 1);
        graph.add_edge(1, 2);
        assert!(!graph.has_cycle());

        graph.add_edge(2, 0);
        assert!(graph.has_cycle());
    }

    #[test]
    fn test_topological_sort() {
        let mut graph = Graph::new(6);
        graph.add_edge(5, 2);
        graph.add_edge(5, 0);
        graph.add_edge(4, 0);
        graph.add_edge(4, 1);
        graph.add_edge(2, 3);
        graph.add_edge(3, 1);

        let result = graph.topological_sort();
        assert!(result.is_some());
    }
}
