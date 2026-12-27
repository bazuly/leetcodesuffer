impl Solution {
    pub fn third_max(mut nums: Vec<i32>) -> i32 {
        nums.sort_by(|a, b| b.cmp(a));
        nums.dedup();

        if nums.len() >= 3 {
            nums[2]
        } else {
            nums[0]
        }
    }
}
