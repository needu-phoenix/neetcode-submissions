use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct KthLargest {
    heap: BinaryHeap<Reverse<i32>>,
    k: usize
}

impl KthLargest {
    pub fn new(k: i32, nums: Vec<i32>) -> Self {
        let mut heap: BinaryHeap<Reverse<i32>> = BinaryHeap::new();

        for item in nums {
            heap.push(Reverse(item));

            if heap.len() > k as usize {
                heap.pop();
            }
        }

        KthLargest { heap, k: k as usize }
    }

    pub fn add(&mut self, val: i32) -> i32 {
        self.heap.push(Reverse(val));

        while self.heap.len() > self.k {
            self.heap.pop();
        }

        self.heap.peek().unwrap().0
    }
}
