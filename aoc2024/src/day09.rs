use advent_of_utils::{AocOption, Solution};

pub struct Day09;

impl Solution for Day09 {
    fn part1(&self, input: String) -> AocOption {
        let blocks: Vec<i32> = input
            .chars()
            .filter_map(|c| c.to_digit(10))
            .map(|d| d as i32)
            .collect();
        let mut expanded_blocks = expand_blocks(blocks);
        fill_blocks(&mut expanded_blocks);
        calc_checksum(expanded_blocks).into()
    }

    fn part2(&self, input: String) -> AocOption {
        let mut blocks: Blocks = Blocks::new(
            input
                .chars()
                .filter_map(|c| c.to_digit(10))
                .map(|d| d as i32)
                .collect(),
        );
        fill_blocks_2(&mut blocks);
        let expanded_blocks = expand_blocks_2(blocks);
        calc_checksum(expanded_blocks).into()
    }
}

fn calc_checksum(blocks: Vec<i32>) -> i64 {
    blocks
        .iter()
        .enumerate()
        .filter(|(_, &v)| v >= 0)
        .map(|(i, &j)| i as i64 * j as i64)
        .sum()
}

fn expand_blocks(blocks: Vec<i32>) -> Vec<i32> {
    let mut expanded_blocks: Vec<i32> = Vec::new();
    let mut index = 0;
    for (i, &amount) in blocks.iter().enumerate() {
        if i % 2 == 0 {
            for _ in 0..amount {
                expanded_blocks.push(index);
            }
            index += 1;
        } else {
            for _ in 0..amount {
                expanded_blocks.push(-1);
            }
        }
    }
    expanded_blocks
}

fn expand_blocks_2(blocks: Blocks) -> Vec<i32> {
    let mut expanded_blocks: Vec<i32> = Vec::new();
    for block in blocks.0 {
        for _ in 0..block.length {
            expanded_blocks.push(block.index);
        }
    }
    expanded_blocks
}
fn fill_blocks(blocks: &mut Vec<i32>) {
    let mut i = 0;
    while i < blocks.len() {
        if blocks[i] == -1 {
            let mut new_value;
            loop {
                new_value = blocks.pop().unwrap();
                if new_value != -1 {
                    break;
                }
            }
            blocks[i] = new_value;
        }
        i += 1;
    }
}

#[derive(PartialEq)]
enum BlockType {
    File,
    Empty,
}

struct Blocks(Vec<Block>);

struct Block {
    what: BlockType,
    index: i32,
    length: i32,
}

impl Block {
    pub fn new(what: BlockType, index: i32, length: i32) -> Self {
        Self {
            what,
            index,
            length,
        }
    }
}

impl Blocks {
    pub fn new(blocks: Vec<i32>) -> Self {
        let mut new = Vec::new();
        let mut index = 0;
        for (i, &length) in blocks.iter().enumerate() {
            if i % 2 == 0 {
                new.push(Block::new(BlockType::File, index, length));
                index += 1;
            } else {
                new.push(Block::new(BlockType::Empty, -1, length));
            }
        }
        Self(new)
    }
}

fn fill_blocks_2(blocks: &mut Blocks) {
    let blocks = &mut blocks.0;

    let mut disk: Vec<i32> = Vec::new();
    for block in blocks.iter() {
        for _ in 0..block.length {
            disk.push(if block.what == BlockType::File {
                block.index
            } else {
                -1
            });
        }
    }

    let mut first_free = vec![0; 10];
    let mut end = disk.len();

    for size in 1..10 {
        while first_free[size] < end {
            let mut free = 0;
            for j in 0..10 {
                if first_free[size] + j < end && disk[first_free[size] + j] == -1 {
                    free += 1;
                } else {
                    break;
                }
            }
            if free == size {
                break;
            }
            first_free[size] += free + 1;
        }
    }

    end -= 1;

    while end > 0 {
        let elem = disk[end];
        if elem == -1 {
            end -= 1;
            continue;
        }

        let mut size = 0;
        for i in 0..10 {
            if end - i > 0 && disk[end - i] == elem {
                size += 1;
            } else {
                break;
            }
        }

        let mut free = first_free[size];
        let mut actual_size = size;
        for poss_size in size + 1..10 {
            if free > first_free[poss_size] {
                free = first_free[poss_size];
                actual_size = poss_size;
            }
        }

        if free < end {
            for i in 0..size {
                disk[free + i] = elem;
                disk[end - i] = -1;
            }

            if actual_size > size {
                let new_val = first_free[actual_size] + size;
                first_free[actual_size - size] = first_free[actual_size - size].min(new_val);
            }

            while first_free[actual_size] < end {
                let mut free = 0;
                for j in 0..10 {
                    if first_free[actual_size] + j < end && disk[first_free[actual_size] + j] == -1
                    {
                        free += 1;
                    } else {
                        break;
                    }
                }
                if free == actual_size {
                    break;
                }
                first_free[actual_size] += free + 1;
            }
        }
        end -= size;
    }

    blocks.clear();
    let mut current_val = disk[0];
    let mut current_count = 1;

    for &val in disk.iter().skip(1) {
        if val == current_val {
            current_count += 1;
        } else {
            blocks.push(Block::new(
                if current_val == -1 {
                    BlockType::Empty
                } else {
                    BlockType::File
                },
                current_val,
                current_count,
            ));
            current_val = val;
            current_count = 1;
        }
    }

    blocks.push(Block::new(
        if current_val == -1 {
            BlockType::Empty
        } else {
            BlockType::File
        },
        current_val,
        current_count,
    ));
}
