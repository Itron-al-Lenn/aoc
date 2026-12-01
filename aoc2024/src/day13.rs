use advent_of_utils::AocOption;
use advent_of_utils::Solution;

pub struct Day13;

impl Solution for Day13 {
    fn part1(&self, input: String) -> AocOption {
        solve(input, false)
    }

    fn part2(&self, input: String) -> AocOption {
        solve(input, true)
    }
}

fn solve(input: String, is_part2: bool) -> AocOption {
    let mut a = vec![vec![0.0; 2]; 2];
    let mut b = [0.0, 0.0];
    let mut result = 0;

    for line in input.lines() {
        if line.contains("Button A") {
            let x: String = line.chars().skip(12).take(2).collect();
            let y: String = line.chars().skip(18).take(2).collect();
            a[0][0] = x.parse::<f64>().unwrap();
            a[0][1] = y.parse::<f64>().unwrap();
        }
        if line.contains("Button B") {
            let x: String = line.chars().skip(12).take(2).collect();
            let y: String = line.chars().skip(18).take(2).collect();
            a[1][0] = x.parse::<f64>().unwrap();
            a[1][1] = y.parse::<f64>().unwrap();
        }
        if line.contains("Prize:") {
            let comma = line.find(",").unwrap();
            let x: String = line.chars().skip(9).take(comma - 9).collect();
            let y: String = line.chars().skip(comma + 4).collect();
            b[0] = x.parse::<f64>().unwrap();
            b[1] = y.parse::<f64>().unwrap();

            if is_part2 {
                b[0] += 10000000000000.0;
                b[1] += 10000000000000.0;
            }

            let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];

            let factor = 1.0 / det;
            let mut inv_a = vec![vec![0.0; 2]; 2];
            inv_a[0][0] = factor * a[1][1];
            inv_a[1][0] = factor * -a[1][0];
            inv_a[0][1] = factor * -a[0][1];
            inv_a[1][1] = factor * a[0][0];

            let a_sol = inv_a[0][0] * b[0] + inv_a[1][0] * b[1];
            let b_sol = inv_a[0][1] * b[0] + inv_a[1][1] * b[1];

            if (b_sol.fract() < 0.001 || b_sol.fract() > 0.999)
                && (a_sol.fract() < 0.01 || a_sol.fract() > 0.999)
            {
                let a = a_sol.round() as i64;
                let b = b_sol.round() as i64;
                result += a * 3 + b;
            }
        }
    }
    result.into()
}
