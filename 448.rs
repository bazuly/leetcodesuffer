use std::collections::HashSet;

impl Solution {
    pub fn find_disappeared_numbers(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len() as i32;
        let seen: HashSet<i32> = nums.into_iter().collect();

        let mut result = Vec::new();

        for i in 1..=n {
            if !seen.contains(&i) {
                result.push(i);
            }
        }
        result
    }
}

// bad solution

impl Solution {
    pub fn find_disappeared_numbers(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut present = vec![false; n + 1];

        for num in nums {
            present[num as usize] = true;
        }
        let mut result = Vec::new();

        for x in 1..=n {
            if !present[x] {
                result.push(x as i32);
            }
        }
        result
    }
}
