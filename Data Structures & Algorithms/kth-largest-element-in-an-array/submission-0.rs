impl Solution {
    pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
        let mut heap: BinaryHeap<Reverse<i32>> = BinaryHeap::new();

        for num in nums {
            heap.push(Reverse(num));

            if heap.len() > k as usize {
                heap.pop();
            }
        }

        heap.peek().unwrap().0
    }
}
