fn main() {
    // part1();
    part2();
}

fn part1() {
    // [9] [*9] [/2] [1->9] [oct] [bksp]
    let example_microwave_functions: [fn(i32) -> i32; 6] =
        [nine, times_nine, divide_by_two, one_to_nine, oct, bksp];

    // [1->9] [0->7] [bksp] [*6] [*9] [9] [2] [oct] [/3]
    let actual_microwave_functions: [fn(i32) -> i32; 9] = [
        one_to_nine,
        zero_to_seven,
        bksp,
        times_six,
        times_nine,
        nine,
        two,
        oct,
        divide_by_three,
    ];

    let microwave_functions = actual_microwave_functions;

    let mut possible_values: Vec<i32> = vec![0; 1];

    for fn1 in microwave_functions {
        let value = 0;
        let value1 = fn1(value);

        for fn2 in microwave_functions {
            let value2 = fn2(value1);

            for fn3 in microwave_functions {
                let value3 = fn3(value2);

                if !possible_values.contains(&value3) {
                    possible_values.push(value3);
                }
            }
        }
    }

    let result: i32 = possible_values.iter().sum();
    print!("{result}");
}

fn part2() {
    // [9] [*9] [/2] [1->9] [oct] [bksp]
    let example_microwave_functions: [fn(i32) -> i32; 6] =
        [nine, times_nine, divide_by_two, one_to_nine, oct, bksp];

    // [1->9] [0->7] [bksp] [*6] [*9] [9] [2] [oct] [/3]
    let actual_microwave_functions: [fn(i32) -> i32; 9] = [
        one_to_nine,
        zero_to_seven,
        bksp,
        times_six,
        times_nine,
        nine,
        two,
        oct,
        divide_by_three,
    ];

    let microwave_functions = actual_microwave_functions;

    let mut possible_values: Vec<i32> = vec![0; 1];
    recursive_check(&mut possible_values, 0, &microwave_functions);

    let result: i32 = possible_values.iter().sum();
    println!("{}", result);
}

fn recursive_check<'a>(
    possible_values: &'a mut Vec<i32>,
    value: i32,
    functions: &[fn(i32) -> i32],
) -> &'a mut Vec<i32> {
    for f in functions {
        let next_value = f(value);

        if digit_count(next_value) > 4 || possible_values.contains(&next_value) {
            continue;
        }

        possible_values.push(next_value);
        recursive_check(possible_values, next_value, functions);
    }

    possible_values
}

fn digit_count(value: i32) -> usize {
    value.to_string().len()
}

fn one_to_nine(input: i32) -> i32 {
    let result = input.to_string().replace("1", "9").parse::<i32>();
    if result.is_err() {
        panic!();
    }
    result.unwrap()
}

fn zero_to_seven(input: i32) -> i32 {
    let result = input.to_string().replace("0", "7").parse::<i32>();
    if result.is_err() {
        panic!();
    }
    result.unwrap()
}

fn bksp(input: i32) -> i32 {
    let mut input_string = input.to_string();
    input_string.pop();

    if input_string.is_empty() {
        return 0;
    }

    let result = input_string.parse::<i32>();
    if result.is_err() {
        panic!();
    }
    result.unwrap()
}

fn times_six(input: i32) -> i32 {
    input * 6
}

fn times_nine(input: i32) -> i32 {
    input * 9
}

fn nine(input: i32) -> i32 {
    if input == 0 {
        return 9;
    }

    let mut input_string = input.to_string();
    input_string.push('9');

    let result = input_string.parse::<i32>();
    if result.is_err() {
        panic!();
    }
    result.unwrap()
}

fn two(input: i32) -> i32 {
    if input == 0 {
        return 2;
    }

    let mut input_string = input.to_string();
    input_string.push('2');

    let result = input_string.parse::<i32>();
    if result.is_err() {
        panic!();
    }
    result.unwrap()
}

fn oct(input: i32) -> i32 {
    let result = format!("{:o}", input).parse::<i32>();
    if result.is_err() {
        print!("{input}");
        panic!();
    }
    result.unwrap()
}

fn divide_by_three(input: i32) -> i32 {
    input / 3
}

fn divide_by_two(input: i32) -> i32 {
    input / 2
}
