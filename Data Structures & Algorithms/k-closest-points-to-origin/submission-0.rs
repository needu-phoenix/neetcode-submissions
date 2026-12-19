use std::collections::BinaryHeap;

impl Solution {
    pub fn k_closest(points: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>> {
        let mut heap: BinaryHeap<(i32, i32, i32)> = BinaryHeap::new();
        let mut metric;

        for point in points {
            metric = point[0] * point[0] + point[1] * point[1];
            heap.push((metric, point[0], point[1]));

            if heap.len() > k as usize {
                heap.pop();
            }
        }

        let mut k_closest_points: Vec<Vec<i32>> = Vec::new();

        for (_, x, y) in heap {
            k_closest_points.push(vec![x, y]);
        }

        k_closest_points
    }
}
