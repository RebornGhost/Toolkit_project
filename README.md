# Rust Beginner's Toolkit 🦀

## Overview

Welcome to the **Rust Beginner's Toolkit**! This project is designed to help you get started with the Rust programming language through a simple, interactive calculator application.

### What is Rust?

Rust is a systems programming language that runs blazingly fast, prevents segfaults, and guarantees thread safety. It's known for:
- **Performance**: As fast as C/C++
- **Safety**: Memory safety without garbage collection
- **Concurrency**: Makes it easier to write concurrent code correctly
- **Great Error Messages**: The compiler helps you fix mistakes

### Project Goal

This toolkit demonstrates fundamental Rust concepts through a **working interactive calculator** that:
- Takes user input
- Performs basic arithmetic operations
- Handles errors gracefully
- Uses Rust's standard library (`std::io`)

### Why This Example?

A calculator is perfect for beginners because it teaches:
- Variables and data types
- User input handling
- Control flow (loops, match expressions)
- Error handling
- Function definitions

---

## System Requirements

### Prerequisites

Before you start, ensure your system meets these requirements:

| Requirement | Version | Notes |
|------------|---------|-------|
| **Rust** | 1.70+ (Recommended: latest stable) | [Install from rustup.rs](https://rustup.rs/) |
| **Cargo** | Latest | Comes with Rust installation |
| **Windows** | Windows 10 / 11 | GNU or MSVC toolchain |
| **macOS** | 10.12+ | Apple Silicon supported |
| **Linux** | Any distribution | GCC/LLVM toolchain recommended |

### Optional Tools

- **VS Code** with [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer) extension
- **Git** for version control

---

## Installation & Setup

### Step 1: Install Rust

**On Windows/macOS/Linux:**

```bash
# Download and run the Rust installer
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Verify installation
rustc --version
cargo --version
```

**Expected Output:**
```
rustc 1.81.0 (ed61e7d7e 2024-07-21)
cargo 1.81.0 (2dbb627eb 2024-07-18)
```

### Step 2: Clone or Download the Project

```bash
# Option 1: Clone from repository
git clone <repository-url>
cd rust-beginners-toolkit

# Option 2: Download directly
# Extract the provided zip file and navigate to the folder
cd rust-beginners-toolkit
```

### Step 3: Build the Project

```bash
# Build the project
cargo build

# Or build with release optimizations
cargo build --release
```

**Expected Output:**
```
Compiling rust-beginners-toolkit v0.1.0
Finished dev [unoptimized + debug info] target(s) in 2.50s
```

### Step 4: Run the Calculator

```bash
# Run in development mode
cargo run

# Or run the compiled binary directly
./target/debug/calculator  # Linux/macOS
.\target\debug\calculator.exe  # Windows
```

---

## Minimal Working Example

### What the Calculator Does

The program is an interactive CLI calculator that allows you to:
1. **Add** two numbers
2. **Subtract** two numbers
3. **Multiply** two numbers
4. **Divide** two numbers (with zero-division check)
5. **Exit** the application

### Expected Output

```
╔════════════════════════════════════════════╗
║    Welcome to Rust Beginner's Toolkit!    ║
║        Simple Interactive Calculator       ║
╚════════════════════════════════════════════╝

--- Choose an operation ---
1. Add two numbers
2. Subtract two numbers
3. Multiply two numbers
4. Divide two numbers
5. Exit

Enter your choice (1-5): 1
Enter the first number: 10
Enter the second number: 5

✅ Result: 10 + 5 = 15
(Operation completed successfully)

--- Choose an operation ---
1. Add two numbers
2. Subtract two numbers
3. Multiply two numbers
4. Divide two numbers
5. Exit

Enter your choice (1-5): 5

👋 Thank you for using the Rust Beginner's Toolkit!
Keep learning Rust! 🦀
```

### Code Walkthrough

The main concepts demonstrated:

**1. Input/Output (I/O)**
```rust
use std::io::{self, Write};

print!("Enter your choice: ");
io::stdout().flush().unwrap(); // Ensure prompt appears
let mut input = String::new();
io::stdin().read_line(&mut input).expect("Failed to read line");
```

**2. Pattern Matching**
```rust
let choice: u32 = match input.trim().parse() {
    Ok(num) => num,
    Err(_) => {
        println!("Invalid input!");
        continue;
    }
};
```

**3. Loops & Control Flow**
```rust
loop {
    // Menu logic
    if choice == 5 {
        break; // Exit loop
    }
}
```

**4. Functions**
```rust
fn read_number() -> Option<f64> {
    let mut input = String::new();
    io::stdin().read_line(&mut input).ok()?;
    input.trim().parse().ok()
}
```

---

## Project Structure

```
rust-beginners-toolkit/
├── Cargo.toml           # Project configuration & dependencies
├── Cargo.lock           # Dependency lock file (generated)
├── src/
│   └── main.rs          # Main calculator program
├── target/              # Compiled binaries (generated)
├── .gitignore           # Git ignore file
├── README.md            # This file
└── TOOLKIT.md           # Full toolkit documentation
```

---

## Key Rust Concepts Explained

### 1. **Ownership & Borrowing**
Rust's unique memory model prevents common bugs without garbage collection.

### 2. **Pattern Matching**
The `match` keyword is powerful for handling multiple outcomes elegantly.

### 3. **Error Handling**
Using `Result` types (`Ok`/`Err`) instead of exceptions.

### 4. **Type System**
Strong static typing with type inference keeps code safe.

### 5. **Modules & Functions**
Organizing code into reusable components.

---

## Troubleshooting

### Issue: `cargo: command not found`

**Solution:**
- Rust installation didn't add to PATH
- Restart your terminal/IDE
- On Windows, reinstall Rust via `rustup-init.exe`

### Issue: `error: linker 'link.exe' not found`

**Solution:**
- Install MSVC toolchain: `rustup toolchain install stable-x86_64-pc-windows-msvc`
- Or use GNU: `rustup toolchain install stable-x86_64-pc-windows-gnu`

### Issue: Program crashes on invalid input

**Solution:**
- This is handled! The program catches parsing errors and asks for retry
- Try entering a valid number next time

### Issue: `error: could not compile`

**Solution:**
```bash
# Update Rust to latest version
rustup update

# Clean and rebuild
cargo clean
cargo build
```

---

## Next Steps After Completing This Toolkit

1. **Read the Official Book**: https://doc.rust-lang.org/book/
2. **Practice**: Try modifying the calculator (add more operations)
3. **Learn Advanced Topics**: Ownership, lifetimes, traits
4. **Build More Projects**: Web servers, CLI tools, games
5. **Join Community**: r/rust, Rust Discord, local meetups

---

## Resources

- **Official Rust Book**: https://doc.rust-lang.org/book/
- **Rust by Example**: https://doc.rust-lang.org/rust-by-example/
- **Rustlings**: https://github.com/rust-lang/rustlings (interactive exercises)
- **Cargo Book**: https://doc.rust-lang.org/cargo/
- **Common Rust Gotchas**: https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html

---

## Contributing & Feedback

Found a bug or have suggestions? Please open an issue or create a pull request!

---

## License

This project is open-source and available for educational purposes.

---

**Happy Learning! 🦀 Keep Coding!**

For questions or issues, refer to the official Rust documentation or community forums.
