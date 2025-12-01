use std::fs;

const INPUT_FILENAME: &str = "../data/input_day01.txt";

fn day01() {
    println!("Reading file {INPUT_FILENAME}");
    let contents =
        fs::read_to_string(INPUT_FILENAME).expect("Should have been able to read the file");

    let actions: Vec<&str> = contents.split("\n").collect();
    let mut dial = 50;
    let mut password = 0;
    let mut clicks = 0;

    for action in actions.iter() {
        if !action.is_empty() {
            let (lhs, rhs) = action.split_at(1);
            let direction: char = lhs.chars().next().unwrap();
            let distance: i32 = rhs.trim().parse::<i32>().unwrap();
            let mut click_made: bool = false;

            if direction == 'L' {
                dial = dial - distance;
                if dial < 0 && (dial + distance) > 0 {
                    let mut current = dial;
                    while current < 0 {
                        current += 100;
                        clicks += 1;
                        click_made = true;
                    }
                } else if dial < 0 && (dial + distance) == 0 {
                    let mut current = dial;
                    while current < 0 {
                        current += 100;
                        if current < 0 {
                            clicks += 1;
                            click_made = true;
                        }
                    }
                }
            } else if direction == 'R' {
                dial = dial + distance;
                if dial > 0 && (dial - distance) < 0 {
                    let mut current = dial;
                    while current > 0 {
                        current -= 100;
                        clicks += 1;
                        click_made = true;
                    }
                } else if dial > 0 && (dial - distance) == 0 {
                    let mut current = dial;
                    while current > 0 {
                        current -= 100;
                        if current > 0 {
                            clicks += 1;
                            click_made = true;
                        }
                    }
                } else if dial > 100 {
                    let mut current = dial;
                    while current > 100 {
                        clicks += 1;
                        click_made = true;
                        current -= 100;
                    }
                }
            } else {
                panic!("Cannot read action {}", action)
            }

            if dial < 0 {
                while dial < 0 {
                    dial += 100;
                }
            } else {
                dial = dial % 100;
            }
            if dial == 0 {
                password += 1
            }
            println!("{}: The dial is moved to {}", action, dial);
            if click_made {
                println!("a click or clicks was added here");
            }
        }
    }
    println!("The final password is {}", password);
    println!("The final password and clicks is {}", password + clicks)
}

fn main() {
    day01();
}
