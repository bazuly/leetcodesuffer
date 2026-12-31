impl Solution {
    pub fn find_restaurant(list1: Vec<String>, list2: Vec<String>) -> Vec<String> {
        let mut min_sum = usize::MAX;
        let mut res = Vec::new();

        for i in list1.len() {
            for j in list2.len() {
                if list1[i] == list2[j] {
                    let sum = i + j;
                    if sum < min_sum {
                        min_sum = sum;
                        res.clear();
                        res.push(list1[i].clone());
                    } else if sum == min_sun {
                        res.push(list1[i].clone());
                    }
                }
            }
        }
        res
    }
}
