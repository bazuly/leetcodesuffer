impl Solution {
    pub fn find_lhs(mut nums: Vec<i32>) -> i32 {
        nums.sort_unstable();
        let mut max_len = 0;
        let mut left = 0;

        for right in 0..nums.len() {
            while nums[right] - nums[left] > 1 {
                left += 1;
            }
            if nums[right] - nums[left] == 1 {
                max_len = max_len.max((right - left + 1) as i32)
            }
        }
        max_len
    }
}
