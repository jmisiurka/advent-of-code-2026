use std::env::args;

mod day1;
mod day10;
mod day11;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;

fn main() -> anyhow::Result<()> {
    let args = args().collect::<Vec<_>>();

    if args.len() < 2 {
        eprintln!("Usage: AoC <day> [<part>]");
    }

    let day = args[1].parse::<u8>()?;

    let solution = match day {
        1 => day1::day1()?,
        2 => day2::day2()?,
        3 => day3::day3()?,
        4 => day4::day4()?,
        5 => day5::day5()?,
        6 => day6::day6()?,
        7 => day7::day7()?,
        8 => day8::day8()?,
        9 => day9::day9()?,
        10 => day10::day10()?,
        11 => day11::day11()?,
        12 => panic!("Not implemented yet"),
        _ => panic!("Invalid day"),
    };

    println!("Day {day} solution:\n{solution}");

    Ok(())
}
