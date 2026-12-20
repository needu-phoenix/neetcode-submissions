struct MedianFinder {
    lower_half: BinaryHeap<i32>,
    upper_half: BinaryHeap<Reverse<i32>>
}

impl MedianFinder {
    pub fn new() -> Self {
        MedianFinder { lower_half: BinaryHeap::new(), upper_half: BinaryHeap::new() }
    }

    pub fn add_num(&mut self, num: i32) {
        if self.lower_half.len() == 0 || *self.lower_half.peek().unwrap() >= num {
            self.lower_half.push(num);
        } else {
           self.upper_half.push(Reverse(num));
        }

        if self.lower_half.len() > (self.upper_half.len() + 1) {
            let item = self.lower_half.pop().unwrap();

            self.upper_half.push(Reverse(item));
        } 

        if self.upper_half.len() > (self.lower_half.len() + 1) {
            let item = self.upper_half.pop().unwrap().0;

            self.lower_half.push(item);
        }
    }

    pub fn find_median(&self) -> f64 {
        let lower_len = self.lower_half.len();
        let upper_len = self.upper_half.len();
        let total_len = lower_len + upper_len;

        if lower_len == 0 {
            return 0.0
        }

        if total_len == 1 {
            return *self.lower_half.peek().unwrap() as f64
        }

        let lower = *self.lower_half.peek().unwrap();
        let upper = self.upper_half.peek().unwrap().0;

        if total_len > 1 && total_len % 2 == 0 {
            return (lower + upper) as f64 / 2 as f64
        } else {
            if lower_len > upper_len {
                return lower as f64
            } else {
                return upper as f64
            }
        }  
    }
}
