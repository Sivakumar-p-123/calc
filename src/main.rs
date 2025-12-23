use clap::Parser;

#[derive(Parser)]
#[command(author, version, about = "Rust CLI Calculator")]
struct Args {
    operation: String,
    num1: f64,
    num2: f64,
}

fn main() {
    let args = Args::parse();

    let result = match args.operation.as_str() {
        "add" => args.num1 + args.num2,
        "sub" => args.num1 - args.num2,
        "mul" => args.num1 * args.num2,
        "div" => {
            if args.num2 == 0.0 {
                eprintln!("Error: Division by zero");
                return;
            }
            args.num1 / args.num2
        }
         {
            eprintln!("Invalid operation. Use add | sub | mul | div");
            return;
        }
    };

    println!("Result: {}", result);
}
