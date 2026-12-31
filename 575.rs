use std::collections::HashSet;

impl Solution {
    pub fn distribute_candies(candy_type: Vec<i32>) -> i32 {
        let max_allowed = candy_type.len() / 2;
        let mut seen = HashSet::with_capacity(max_allowed);

        for candy in candy_type {
            seen.insert(candy);
            if seen.len() == max_allowed {
                return max_allowed as i32;
            }
        }
        seen.len() as i32
    }
}
