use std::hint::unreachable_unchecked;

use binary::{output, read_raw};

fn main() {
    let mut program: Vec<_> = read_raw();
    // Remove newline character
    while program.last().is_some_and(u8::is_ascii_whitespace) {
        program.pop();
    }

    let p1 = run(program.iter());
    program.sort_unstable_by_key(sort_order);
    let p2 = run(program.iter());

    output(p1, p2);
}

#[inline]
fn run<'a>(program: impl Iterator<Item = &'a u8>) -> usize {
    let mut current = &b'r';
    program
        .into_iter()
        .map(|next| -> usize {
            let steps = distance(current, next);
            current = next;
            steps
        })
        .sum()
}

#[inline]
fn sort_order(c: &u8) -> usize {
    match c {
        b'r' => 0,
        b'v' => 1,
        b'b' => 2,
        b'g' => 3,
        b'y' => 4,
        b'o' => 5,
        _ => unsafe { unreachable_unchecked() },
    }
}

#[inline]
fn index(c: &u8) -> usize {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unsafe { unreachable_unchecked() },
    }
}

#[inline]
fn distance(current: &u8, next: &u8) -> usize {
    let current_index = index(current);
    let next_index = index(next);
    if next_index > current_index {
        next_index - current_index
    } else {
        6 - (current_index - next_index)
    }
}
