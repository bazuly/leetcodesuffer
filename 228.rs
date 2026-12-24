impl Solution {
    pub fn summary_ranges(nums: Vec<i32>) -> Vec<String> {
        let mut res = Vec::new();
        let n = nums.len();
        let mut i = 0;

        while i < n {
            let start = nums[i];

            while i + 1 < n && nums[i + 1] - nums[i] == 1 {
                i += 1;
            }
            let end = nums[i];

            if start == end {
                res.push(start.to_string());
            } else {
                res.push(formta!("{}->{}", start, end));
            }
            i += 1;
        }
        res
    }
}
