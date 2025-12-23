use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let op = &args[1];
    let a: f64 = args[2].parse().unwrap();
    let b: f64 = args[3].parse().unwrap();

    let result = match op.as_str() {
        "add" => a + b,
        "sub" => a - b,
        "mul" => a * b,
        "div" => {
            if b == 0.0 {
                panic!("Division by zero");
            }
            a / b
        }
        _ => panic!("Invalid operation"),
    };

    println!("Result: {}", result);
}
