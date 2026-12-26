// wordsDict = ["practice", "makes", "perfect", "coding", "makes"], word1 = "coding", word2 = "practice"

impl Solution {
    pub fn shortest_distance(words_dict: Vec<String>, word1: String, word2: String) -> i32 {
        let mut idx1: Option<usize> = None;
        let mut idx2: Option<usize> = None;
        let mut min_dist = usize::MAX;

        for (i, word) in words_dict.iter().enume() {
            if word == &word1 {
                idx1 = Some(i);
            } else if word == &word2 {
                idx2 = Some(i);
            }

            if let (Some(i1), Some(i2)) = (idx1, idx2) {
                min_dist = min_dist.min(i1.abs_diff(i2));
            }
        }
        min_dist
    }
}
