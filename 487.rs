impl Solution {
    pub fn find_max_consecutive_ones(nums: Vec<i32>) -> i32 {
        let mut left = 0;
        let mut zeroes = 0;
        let mut max_len = 0;

        for right in 0..nums.len() {
            if nums[right] == 0 {
                zeroes += 1;
            }

            while zeroes > 1 {
                if nums[left] == 0 {
                    zeroes -= 1;
                }
                left += 1;
            }
            max_len = max_len.max((right - left + 1) as i32)
        }

        max_len
    }
}
