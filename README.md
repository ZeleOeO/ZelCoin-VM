# ZelCoin SB

A Rust-based Stack Virtual Machine (VM) implementation

## Technologies

![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange?logo=rust&logoColor=white)
![Cargo](https://img.shields.io/badge/Cargo-Build--Tool-red?logo=rust&logoColor=white)
![HashMap](https://img.shields.io/badge/State-Persistent--Ledger-blue)

## Prerequisites
- Rust Toolchain (rustc & cargo)
- **Optional** - Hex Editor (to view raw bytecode)
- **Optional** - An IDE such as VSCode (with rust-analyzer) or IntelliJ Rust. I personally use my terminal with nvim

## Installation (Will work on both powershell and bash/zsh terminals)
1. Clone the repository:
   ```bash
   git clone https://github.com/ZeleOeO/ZelCoin-VM.git
    ```

2. Navigate to the project directory:
    ```bash
    cd ZelCoin-VM
    ```

3. Ensure Rust is installed by running `cargo --version`

### Run Application

1. Run the VM with the default transaction vectors:
    ```shell
    cargo run
    ```

## Usage

* **Opcode Execution**
* The VM processes a `Vec<u8>` of instructions.
* It uses a LIFO stack (`Vec<i32>`) for all arithmetic and logical operations.
* **Global State**
* **Storage**: Persistent key-value pairs are stored in a `global_storage` HashMap.
* **Balances**: The `global_balance_ledger` tracks account funds across multiple transactions.
* **Access Control**
* Built-in security through the `CALLER` opcode.
* Uses `EQUALS` and `JUMPI` to verify identities before sensitive operations like `SEND`.


## Tests

I don't have a massive test suite yet, but if i do come back to it, you can run the unit tests with this
  ```shell
  cargo test
  ```
You can also test custom logic by editing the `program_instructions` vectors in `main.rs` and observing the stack/storage logs.

## Steps to Contribute

Contributions are more than welcome, I'm still working on the opcode set though, so... keep that in mind or something.

1. Open an issue first so I can like keep track, but if that's too much stress that's fine too
2. Fork the Repository
3. Clone your fork
4. Create a new branch
    ```bash
    git checkout -b your-branch-name
    ```
5. Make your change
6. Commit your change, please
use [Conventional Commits](https://gist.github.com/qoomon/5dfcdf8eec66a051ecd85625518cfd13) if you can.
7. Push your change
8. Make a pull request and reference your issue 


Please stick to idiomatic Rust patterns, don't mess up my already spaghetti code.

### ***TODO***
- [ ] Standardize Gas: Implement a get_gas_cost(opcode) function so gas logic isn't scattered inside the match arms.
- [ ] Add 0x0F POP: Implement an opcode to remove the top item from the stack without using it.
- [ ] Pre-validation: Add a check before run() starts to ensure the program_instructions isn't empty and the initial gas is positive.
- [ ] Transaction Struct: Create a wrapper that includes sender, destination, data (bytecode), and gas_limit.
- [ ] Block Bundling: Create a Block struct that holds a Vec<Transaction>.
- [ ] State Journaling: Modify the VM so it writes to a temporary "pending" storage. Only merge these changes into global_storage if the entire block of transactions executes without a REVERT.
- [ ] Gas Refunds: Implement a logic to return unused gas to the caller_id balance after a successful execution.
- [ ] Address Hashing: Move from i32 IDs to 20-byte addresses (or at least a hashed string representation).
- [ ] SHA256 Opcode: Integrate the sha2 crate to allow the VM to hash data on the stack.
- [ ] Signature Verification: Add a placeholder (or use ed25519-dalek) to verify that a transaction was actually signed by the sender.
- [ ] The "Zel-Asm" Assembler: Write a small script/function that parses a string of mnemonics (e.g., "PUSH 10, PUSH 1, ADD") into your Vec<u8>.
- [ ] Snapshotting: Add a function to dump the state of the global_storage to a JSON file so you can resume the "chain" later.
- [ ] Visual Debugger: Create a mode that prints the Stack, PC, and Gas remaining after every single step, not just at the end.


### ***Notes***
Like:

* Execution is stack-based rather than object-based.
* Memory safety is guaranteed by Rust's ownership model.
* Logic includes `JUMPDEST` validation to prevent instruction pointer hijacking.

--- 

### Engine

| Hex | Mnemonic | Gas Cost | Logic Category | Description |
| :--- | :--- | :--- | :--- | :--- |
| `0x00` | **HALT** | 0 | Termination | Stops execution successfully. |
| `0x01` | **PUSH** | 2 | Stack | Pushes the next byte from bytecode onto the stack. |
| `0x02` | **ADD** | 3 | Math | Pops two items, adds them, and pushes the result. |
| `0x03` | **SSTORE** | 5 | Storage | Saves a value to persistent storage (Key/Value). |
| `0x04` | **SLOAD** | 5 | Storage | Loads a value from persistent storage into the stack. |
| `0x05` | **JUMPDEST** | 1 | Flow | Validates a jump target address. |
| `0x06` | **JUMP** | 2 | Flow | Sets the Program Counter to the stack's top value. |
| `0x07` | **JUMPI** | 1 | Flow | Conditional jump if the stack condition is non-zero. |
| `0x08` | **LESSTHAN** | 1 | Logic | Pushes 1 if `a < b`, else 0. |
| `0x09` | **MORETHAN** | 1 | Logic | Pushes 1 if `a > b`, else 0. |
| `0x0A` | **EQUALS** | 1 | Logic | Pushes 1 if `a == b`, else 0. |
| `0x0B` | **DUP** | 1 | Stack | Duplicates the top item on the stack. |
| `0x0C` | **CALLER** | 1 | Identity | Pushes the transaction sender's ID to the stack. |
| `0x0D` | **BALANCE** | 1 | Ledger | Retrieves the balance for a specific ID. |
| `0x0E` | **SEND** | 1 | Ledger | Transfers funds between accounts in the ledger. |
| `0x10` | **REVERT** | 0 | Termination | Aborts execution and rolls back state changes. |
