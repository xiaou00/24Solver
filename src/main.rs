use std::collections::HashSet;
use std::env;
use std::time::SystemTime;

const TARGET: f64 = 24.0;
const EPS: f64 = 1e-9;

fn apply(a: f64, b: f64, op: u8) -> Option<f64> {
    match op {
        0 => Some(a + b),
        1 => Some(a - b),
        2 => Some(a * b),
        3 => {
            if b.abs() > EPS {
                Some(a / b)
            } else {
                None
            }
        }
        _ => unreachable!(),
    }
}

fn op_str(op: u8) -> &'static str {
    match op {
        0 => "+",
        1 => "-",
        2 => "*",
        3 => "/",
        _ => unreachable!(),
    }
}

fn fmt_num(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{}", n)
    }
}

fn solve(nums: &[f64; 4]) -> Vec<String> {
    let mut solutions: HashSet<String> = HashSet::new();

    // All permutations of 4 indices, sum = 6
    let perms: Vec<[usize; 4]> = (0..4)
        .flat_map(|a| (0..4).map(move |b| (a, b)))
        .flat_map(|(a, b)| (0..4).map(move |c| (a, b, c)))
        .filter(|&(a, b, c)| a != b && b != c && a != c)
        .map(|(a, b, c)| [a, b, c, 6 - a - b - c])
        .collect();

    for perm in &perms {
        let [a, b, c, d] = [nums[perm[0]], nums[perm[1]], nums[perm[2]], nums[perm[3]]];
        let [sa, sb, sc, sd] = [fmt_num(a), fmt_num(b), fmt_num(c), fmt_num(d)];

        for op1 in 0u8..4 {
            for op2 in 0u8..4 {
                for op3 in 0u8..4 {
                    let [o1, o2, o3] = [op_str(op1), op_str(op2), op_str(op3)];

                    // ((a op1 b) op2 c) op3 d
                    if let Some(ab) = apply(a, b, op1) {
                        if let Some(abc) = apply(ab, c, op2) {
                            if let Some(r) = apply(abc, d, op3) {
                                if (r - TARGET).abs() < EPS {
                                    solutions.insert(format!(
                                        "(({sa} {o1} {sb}) {o2} {sc}) {o3} {sd}"
                                    ));
                                }
                            }
                        }
                        // (a op1 b) op2 (c op3 d)
                        if let Some(cd) = apply(c, d, op3) {
                            if let Some(r) = apply(ab, cd, op2) {
                                if (r - TARGET).abs() < EPS {
                                    solutions.insert(format!(
                                        "({sa} {o1} {sb}) {o2} ({sc} {o3} {sd})"
                                    ));
                                }
                            }
                        }
                    }

                    // (a op1 (b op2 c)) op3 d
                    if let Some(bc) = apply(b, c, op2) {
                        if let Some(abc) = apply(a, bc, op1) {
                            if let Some(r) = apply(abc, d, op3) {
                                if (r - TARGET).abs() < EPS {
                                    solutions.insert(format!(
                                        "({sa} {o1} ({sb} {o2} {sc})) {o3} {sd}"
                                    ));
                                }
                            }
                        }
                        // a op1 ((b op2 c) op3 d)
                        if let Some(bcd) = apply(bc, d, op3) {
                            if let Some(r) = apply(a, bcd, op1) {
                                if (r - TARGET).abs() < EPS {
                                    solutions.insert(format!(
                                        "{sa} {o1} (({sb} {o2} {sc}) {o3} {sd})"
                                    ));
                                }
                            }
                        }
                    }

                    // a op1 (b op2 (c op3 d))
                    if let Some(cd) = apply(c, d, op3) {
                        if let Some(bcd) = apply(b, cd, op2) {
                            if let Some(r) = apply(a, bcd, op1) {
                                if (r - TARGET).abs() < EPS {
                                    solutions.insert(format!(
                                        "{sa} {o1} ({sb} {o2} ({sc} {o3} {sd}))"
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut result: Vec<String> = solutions.into_iter().collect();
    result.sort();
    result
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 5 {
        eprintln!("Usage: {} <数1> <数2> <数3> <数4>", args[0]);
        std::process::exit(1);
    }

    let parsed: Result<Vec<f64>, _> = args[1..5].iter().map(|s| s.parse::<f64>()).collect();

    let nums = match parsed {
        Ok(v) => [v[0], v[1], v[2], v[3]],
        Err(_) => {
            std::process::exit(1);
        }
    };

    let solutions = solve(&nums);

    if solutions.is_empty() {
        println!(
            "{} {} {} {} 无解",
            fmt_num(nums[0]),
            fmt_num(nums[1]),
            fmt_num(nums[2]),
            fmt_num(nums[3])
        );
    } else {
        let seed = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as usize)
            .unwrap_or(0);
        let sol = &solutions[seed % solutions.len()];
        println!("{sol} = 24");
    }
}
