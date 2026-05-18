use std::io::{self,BufRead};


fn max_maintainace_tasks(mut intervals: Vec<(i32,i32)>) -> i32 {
    if intervals.is_empty() {
        return 0;
    }
    intervals.sort_by_key(|&(_,end)| end);

    let mut count = 1;
    let mut last_end = intervals[0].1;
    for &(start,end) in intervals.iter().skip(1) {
        if start >= last_end {
            count += 1;
            last_end = end;
        }
    }
    count
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let n : usize = lines.next().unwrap().unwrap().trim().parse().unwrap();
    let mut intervals = Vec::new();
    for _ in 0..n {
        let line = lines.next().unwrap().unwrap();
        let mut parts = line.trim().split_whitespace();
        let start: i32 = parts.next().unwrap().parse().unwrap();
        let end: i32 = parts.next().unwrap().parse().unwrap();
        intervals.push((start,end));
    }
    let ans = max_maintainace_tasks(intervals);
    println!("{ans:?}");
}