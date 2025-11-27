// ============================================================================
// Rust Beginner's Toolkit: Interactive CLI Calculator
// A minimal working example to learn Rust fundamentals
// ============================================================================

use std::io::{self, Write};

fn main() {
    println!("╔════════════════════════════════════════════╗");
    println!("║    Welcome to Rust Beginner's Toolkit!    ║");
    println!("║        Simple Interactive Calculator       ║");
    println!("╚════════════════════════════════════════════╝\n");

    loop {
        // Display menu
        println!("\n--- Choose an operation ---");
        println!("1. Add two numbers");
        println!("2. Subtract two numbers");
        println!("3. Multiply two numbers");
        println!("4. Divide two numbers");
        println!("5. Exit");
        print!("\nEnter your choice (1-5): ");
        io::stdout().flush().unwrap(); // Flush to ensure prompt appears

        // Read user input for operation choice
        let mut choice = String::new();
        io::stdin()
            .read_line(&mut choice)
            .expect("Failed to read line");

        // Trim whitespace and parse to integer
        let choice: u32 = match choice.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("❌ Invalid input! Please enter a number between 1 and 5.");
                continue;
            }
        };

        // Exit condition
        if choice == 5 {
            println!("\n👋 Thank you for using the Rust Beginner's Toolkit!");
            println!("Keep learning Rust! 🦀\n");
            break;
        }

        // Validate choice
        if choice < 1 || choice > 4 {
            println!("❌ Invalid choice! Please select between 1 and 4 for operations.");
            continue;
        }

        // Get first number from user
        print!("Enter the first number: ");
        io::stdout().flush().unwrap();
        let num1 = match read_number() {
            Some(n) => n,
            None => {
                println!("❌ Invalid number! Please try again.");
                continue;
            }
        };

        // Get second number from user
        print!("Enter the second number: ");
        io::stdout().flush().unwrap();
        let num2 = match read_number() {
            Some(n) => n,
            None => {
                println!("❌ Invalid number! Please try again.");
                continue;
            }
        };

        // Perform calculation based on user choice
        let _result = match choice {
            1 => {
                let res = num1 + num2;
                println!("\n✅ Result: {} + {} = {}", num1, num2, res);
                res
            }
            2 => {
                let res = num1 - num2;
                println!("\n✅ Result: {} - {} = {}", num1, num2, res);
                res
            }
            3 => {
                let res = num1 * num2;
                println!("\n✅ Result: {} × {} = {}", num1, num2, res);
                res
            }
            4 => {
                if num2 == 0.0 {
                    println!("\n❌ Error: Cannot divide by zero!");
                    continue;
                }
                let res = num1 / num2;
                println!("\n✅ Result: {} ÷ {} = {:.2}", num1, num2, res);
                res
            }
            _ => unreachable!(), // This should never happen due to validation above
        };

        println!("(Operation completed successfully)\n");
    }
}

/// Helper function to read a number from user input
/// Returns Some(f64) if valid, None if invalid
fn read_number() -> Option<f64> {
    let mut input = String::new();
    io::stdin().read_line(&mut input).ok()?;
    input.trim().parse().ok()
}
