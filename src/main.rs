use std::io;

fn main() {
    println!("Simple Rust Calculator");
    println!("Enter: number operator number (e.g. 5 + 3)");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read");

    let parts: Vec<&str> = input.trim().split_whitespace().collect();

    if parts.len() != 3 {
        println!("Please enter: number op number");
        return;
    }

    let a: f64 = parts[0].parse().unwrap_or(0.0);
    let op = parts[1];
    let b: f64 = parts[2].parse().unwrap_or(0.0);

    let result = match op {
        "+" => a + b,
        "-" => a - b,
        "*" => a * b,
        "/" => if b != 0.0 { a / b } else {
            println!("Error: division by zero");
            return;
        },
        _ => {
            println!("Unknown operator: {}", op);
            return;
        }
    };

    println!("{} {} {} = {}", a, op, b, result);
}