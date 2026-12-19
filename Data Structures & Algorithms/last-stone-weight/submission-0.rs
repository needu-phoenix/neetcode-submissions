use std::collections::BinaryHeap;

impl Solution {
    pub fn last_stone_weight(stones: Vec<i32>) -> i32 {
        let mut heap: BinaryHeap<i32> = BinaryHeap::from(stones);

        let mut stone_one;
        let mut stone_two;

        while heap.len() > 1 {
            stone_one = heap.pop(); // y
            stone_two = heap.pop(); // x

            if stone_two != stone_one {
                heap.push(stone_one.unwrap() - stone_two.unwrap());
            }
        }


        heap.pop().unwrap_or(0)
    }
}
