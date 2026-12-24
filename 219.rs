use std::collections::HashSet;

impl Solution {
    pub fn contains_nearby_duplicate(nums: Vec<i32>, k: i32) -> bool {
        let k = k as usize;
        let mut window = HashSet::with_capacity(k);

        for (i, &num) in nums.enumerate() {
            // если не дает добавить в сет,
            // значит элемент уже есть, возвращаем true
            if !window.insert(num) {
                return true;
            }
            if window.len() > k {
                window.remove(&nums[i - k]);
            }
        }
        false
    }
}
