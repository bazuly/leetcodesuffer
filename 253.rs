impl Solution {
    pub fn min_meeting_rooms(intervals: Vec<Vec<i32>>) -> i32 {
        let n = intervals.len();
        let mut starts: Vec<i32> = Vec::with_capacity(n);
        let mut ends: Vec<i32> = Vec::with_capacity(n);

        for interval in intervals {
            starts.push(interval[0]);
            ends.push(interval[1]);
        }

        starts.sort();
        ends.sort();

        let mut rooms = 0;
        let mut end_pointer = 0;

        for start in starts {
            if start < ends[end_pointer] {
                rooms += 1;
            } else {
                end_pointer += 1;
            }
        }
        rooms
    }
}
