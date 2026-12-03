impl Solution {
    pub fn two_sum_less_than_k(nums: Vec<i32>, k: i32) -> i32 {
        let mut best = -1;
        nums.sort();
        let mut left = 0;
        let mut right = nums.len().saturating_sub(1));

        while left < right {
            let s = nums[left] + nums[right];
            if s < k {
                best = best.max(s);
                left += 1;
            } else {
                right += 1;
            }
        }
        best

    }
}
