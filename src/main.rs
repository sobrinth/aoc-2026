#![allow(dead_code)]
mod day01;
mod day02;
mod day03;
mod day04;
mod shared;

aoc_main::main! {
    year 2026;
    day01 => part_1, part_2;
    day02 => part_1, part_2_stupid, part_2_general;
    day03 => part_1, part_2;
    day04 => part_1, part_2;
}
