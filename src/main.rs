// I'm using opcode cause of my emulator experience, it just calls to me
use std::collections::HashMap;

#[derive(PartialEq, Eq, Debug)]
enum OPCODE {
    PUSH,
    ADD,
    HALT,
    SSTORE,
    SLOAD,
    JUMPDEST,
    JUMP,
    JUMPI,
    LESSTHAN,
    MORETHAN,
    EQUALS,
    DUP,
    CALLER,
    BALANCE,
    SEND,
    REVERT,
    ERROR,
}

#[derive(Debug)]
struct VM {
    stack: Vec<i32>,
    program_counter: usize,
    program_instructions: Vec<u8>,
    gas: i32,
    storage: HashMap<i32, i32>,
    caller_id: i32,
    balance_ledger: HashMap<i32, i32>,
}

fn match_opcode_to_byte(instruction: u8) -> OPCODE {
    match instruction {
        0x00 => OPCODE::HALT,
        0x01 => OPCODE::PUSH,
        0x02 => OPCODE::ADD,
        0x03 => OPCODE::SSTORE,
        0x04 => OPCODE::SLOAD,
        // Only opcode a jump is allowed to take place
        0x05 => OPCODE::JUMPDEST,
        0x06 => OPCODE::JUMP,
        0x07 => OPCODE::JUMPI,
        0x08 => OPCODE::LESSTHAN,
        0x09 => OPCODE::MORETHAN,
        0x0A => OPCODE::EQUALS,
        0x0B => OPCODE::DUP,
        0x0C => OPCODE::CALLER,
        0x0D => OPCODE::BALANCE,
        0x0E => OPCODE::SEND,
        0x10 => OPCODE::REVERT,
        _ => OPCODE::ERROR,
    }
}

fn stop_vm(vm: &VM, reason: &str, is_error: bool) {
    if is_error {
        println!("Error at byte {}", vm.program_counter + 1);
    }
    println!("Stack: {:?}", vm.stack);
    println!("{reason}")
}

impl VM {
    fn new(program_instructions: Vec<u8>, gas: i32, caller_id: i32) -> Self {
        VM {
            stack: Vec::new(),
            gas: gas,
            program_instructions: program_instructions,
            program_counter: 0,
            storage: HashMap::new(),
            caller_id: caller_id,
            balance_ledger: HashMap::new(),
        }
    }

    fn run(
        &mut self,
        global_storage: &HashMap<i32, i32>,
        global_balance_ledger: &HashMap<i32, i32>,
    ) -> Result<(i32, HashMap<i32, i32>, HashMap<i32, i32>), i32> {
        println!("Starting VM...");
        let initial_gas = self.gas.clone();
        while self.program_counter < self.program_instructions.len() && self.gas > 0 {
            let opcode = match_opcode_to_byte(self.program_instructions[self.program_counter]);
            match opcode {
                OPCODE::HALT => {
                    stop_vm(&self, "Program Executed Successfully", false);
                    return Ok((
                        initial_gas - self.gas,
                        self.storage.clone(),
                        self.balance_ledger.clone(),
                    ));
                }
                OPCODE::PUSH => {
                    let Some(push_item) =
                        Some(self.program_instructions.get(self.program_counter + 1))
                    else {
                        stop_vm(&self, "Incomplete Bytecode: PUSH needs data", true);
                        return Err(initial_gas - self.gas);
                    };
                    self.stack.push(*push_item.unwrap() as i32);
                    println!("Pushed item: {}", push_item.unwrap());
                    self.program_counter += 2;
                    self.gas -= 2;
                }
                OPCODE::ADD => {
                    if self.stack.len() >= 2 {
                        let num_1 = self.stack.pop().unwrap();
                        let num_2 = self.stack.pop().unwrap();
                        self.stack.push(num_1 + num_2);
                        println!("Operation: {}+{} = {}", num_1, num_2, num_1 + num_2);
                    } else {
                        stop_vm(&self, "Stack Underflow", true);
                        return Err(initial_gas - self.gas);
                    }
                    self.program_counter += 1;
                    self.gas -= 3;
                }
                OPCODE::SSTORE => {
                    if self.stack.len() >= 2 {
                        let key = self.stack.pop().unwrap();
                        let value = self.stack.pop().unwrap();
                        self.storage.insert(key, value);
                        println!("Successfully stored key: {key}, value: {value}");
                    } else {
                        stop_vm(&self, "Stack Underflow", true);
                        return Err(initial_gas - self.gas);
                    }
                    self.program_counter += 1;
                    self.gas -= 5;
                }
                OPCODE::SLOAD => {
                    if self.stack.len() >= 1 {
                        let key = self.stack.pop().unwrap();
                        let mut value = self.storage.get(&key);
                        // Check vm storage for the key or some shi
                        if value.is_none() {
                            value = global_storage.get(&key);
                        }
                        self.stack.push(*value.unwrap_or(&0));
                        println!("Loaded {} with key {}", value.unwrap_or(&0), key);
                    } else {
                        stop_vm(&self, "Stack Underflow", true);
                        return Err(initial_gas - self.gas);
                    }
                    self.program_counter += 1;
                    self.gas -= 5;
                }
                OPCODE::JUMPDEST => {
                    println!(
                        "This is a jump destination at byte: {}",
                        self.program_instructions[self.program_counter]
                    );
                    self.program_counter += 1;
                    self.gas -= 1;
                }
                OPCODE::JUMP => {
                    if self.stack.len() >= 1 {
                        println!("JUMP!");
                        let destination = self.stack.pop().unwrap() as usize;
                        let dest_opcode =
                            match_opcode_to_byte(self.program_instructions[destination]);
                        if dest_opcode == OPCODE::JUMPDEST {
                            self.program_counter = destination;
                        } else {
                            println!(
                                "Opcode: {:?} at byte {} is not a valid Jump Destination",
                                dest_opcode, destination
                            );
                            stop_vm(&self, "Invalid Jump Destination", true);
                            return Err(initial_gas - self.gas);
                        }
                    }
                    self.gas -= 2;
                }
                OPCODE::JUMPI => {
                    if self.stack.len() >= 2 {
                        let destination = self.stack.pop().unwrap() as usize;
                        let condition = self.stack.pop().unwrap();

                        if condition != 0 {
                            // perform normal jump
                            println!("JUMP If!");
                            let dest_opcode =
                                match_opcode_to_byte(self.program_instructions[destination]);
                            if dest_opcode == OPCODE::JUMPDEST {
                                self.program_counter = destination;
                            } else {
                                println!(
                                    "Opcode: {:?} at byte {} is not a valid Jump Destination",
                                    dest_opcode, destination
                                );
                                stop_vm(&self, "Invalid Jump Destination", true);
                                return Err(initial_gas - self.gas);
                            }
                        } else {
                            self.program_counter += 1;
                        }
                        self.gas -= 1;
                    }
                }
                OPCODE::LESSTHAN => {
                    if self.stack.len() >= 2 {
                        let b = self.stack.pop().unwrap();
                        let a = self.stack.pop().unwrap();
                        println!("{} > {}", a, b);
                        if a < b {
                            self.stack.push(1);
                        } else {
                            self.stack.push(0);
                        }
                    }
                    self.program_counter += 1;
                    self.gas -= 1;
                }
                OPCODE::MORETHAN => {
                    if self.stack.len() >= 2 {
                        let b = self.stack.pop().unwrap();
                        let a = self.stack.pop().unwrap();
                        println!("{} < {}", a, b);
                        if a > b {
                            self.stack.push(1);
                        } else {
                            self.stack.push(0);
                        }
                    }
                    self.program_counter += 1;
                    self.gas -= 1;
                }
                OPCODE::EQUALS => {
                    if self.stack.len() >= 2 {
                        let b = self.stack.pop().unwrap();
                        let a = self.stack.pop().unwrap();
                        println!("{} = {}", a, b);
                        if a == b {
                            self.stack.push(1);
                        } else {
                            self.stack.push(0);
                        }
                    }
                    self.program_counter += 1;
                    self.gas -= 1;
                }
                OPCODE::DUP => {
                    if self.stack.len() >= 1 {
                        let dup_item = self.stack.pop().unwrap();
                        self.stack.append(&mut vec![dup_item, dup_item]);
                        self.program_counter += 1;
                        self.gas -= 1;
                    }
                }
                OPCODE::CALLER => {
                    println!("Added caller_id: {} to stack", self.caller_id);
                    self.stack.push(self.caller_id);
                    self.program_counter += 1;
                    self.gas -= 1;
                }
                OPCODE::BALANCE => {
                    if self.stack.len() >= 1 {
                        // let balance = global_balance_ledger.ge;
                        let target_id = self.stack.pop().unwrap();
                        println!("Retrieving balance for {}", target_id);
                        if let Some(balance) = global_balance_ledger.get(&target_id) {
                            println!("Balance of target ID is {}", balance);
                            self.stack.push(*balance);
                        } else {
                            stop_vm(&self, "Target ID's balance not found", true);
                            return Err(initial_gas - self.gas);
                        }
                        self.program_counter += 1;
                        self.gas -= 1;
                    }
                }
                OPCODE::SEND => {
                    if self.stack.len() >= 2 {
                        let amount = self.stack.pop().unwrap();
                        let target_id = self.stack.pop().unwrap();
                        let caller_balance = global_balance_ledger.get(&self.caller_id);
                        let target_balance = global_balance_ledger.get(&target_id);
                        if caller_balance.is_some() && target_balance.is_some() && amount >= 0 {
                            let mut call_balance = caller_balance.unwrap().clone();
                            let mut targ_balance = target_balance.unwrap().clone();
                            if call_balance < amount {
                                stop_vm(
                                    &self,
                                    "Caller balance is not enough to complete transaction",
                                    true,
                                );
                                return Err(initial_gas - self.gas);
                            }
                            call_balance -= amount;
                            targ_balance += amount;
                            self.balance_ledger.insert(target_id, targ_balance);
                            self.balance_ledger.insert(self.caller_id, call_balance);
                            println!("VM balance_ledger: {:?}", self.balance_ledger);
                        } else {
                            stop_vm(
                                &self,
                                "Balance not available for either caller or target",
                                true,
                            );
                            return Err(initial_gas - self.gas);
                        }
                        self.program_counter += 1;
                        self.gas -= 1;
                    }
                }
                OPCODE::REVERT => {
                    stop_vm(&self, "Program Failed Intentionally", true);
                    println!("Program Failed Intentionally");
                    return Err(initial_gas - self.gas);
                }
                OPCODE::ERROR => {
                    stop_vm(&self, "Uknown bytecode", true);
                    return Err(initial_gas - self.gas);
                }
            }
            println!("Stack: {:?}", self.stack);
        }
        stop_vm(&self, "Out of Gas!", true);
        return Err(initial_gas - self.gas);
    }
}

fn main() {
    let program_instructions_1: Vec<u8> = vec![
        0x01, 10, // PUSH 10 (value)
        0x01, 1,    // PUSH 1 (key)
        0x03, // SSTORE
        0x00, // HALT
    ];
    let program_instructions: Vec<u8> = vec![
        0x01, 0x01, // 0: PUSH 1 (The Storage Key we will use)
        0x01, 0x00, // 2: PUSH 0 (The initial value of our counter)
        0x05, // 4: JUMPDEST (Loop starts here)
        0x01, 0x01, // 5: PUSH 1 (Value to add)
        0x02, // 7: ADD (Increments the counter on the stack)
        0x0B, // DUPE: Dupes counter
        0x01, 0x01, // 8: PUSH 1 (The Key again for SSTORE)
        0x03, // 10: SSTORE (Saves current counter to Storage)
        0x01, 0x01, // 11: PUSH 1 (Key to reload it for comparison)
        0x04, // 13: SLOAD (Get counter back onto stack)
        0x01, 0x05, // 14: PUSH 5 (The limit)
        0x08, // 16: LESSTHAN (Is counter < 5?)
        0x01, 0x04, // 17: PUSH 4 (The index of JUMPDEST)
        0x07, // 19: JUMPI (Jump to 4 if LESSTHAN is 1)
        0x00, // 20: HALT
    ];
    let mut global_storage: HashMap<i32, i32> = HashMap::new();
    let mut global_balance_ledger: HashMap<i32, i32> = HashMap::new();
    global_balance_ledger.insert(213, 1);
    global_balance_ledger.insert(2, 1);
    global_storage.insert(1, 50);

    // Running Transaction 1
    println!("\n--Running Transaction 1--");
    let mut vm1 = VM::new(program_instructions, 200, 213);
    // match vm1.run(&global_storage, &global_balance_ledger) {
    //     Ok((gas, storage, balance_ledger)) => {
    //         global_storage.extend(storage.clone());
    //         println!("Successfully run");
    //         println!("Gas Used {gas}");
    //         println!("Storage {:?}", storage);
    //         println!("Global Storage: {:?}, ", global_storage);
    //         println!("Balance Ledger: {:?}", balance_ledger);
    //     }
    //     Err(gas) => {
    //         println!("Unsuccessfully run");
    //         println!("Gas Used {gas}");
    //         println!("Global Storage: {:?}, ", global_storage);
    //     }
    // }

    // Running Transaction 2
    let program_instructions_2 = vec![
        0x0C, // 0: CALLER
        0x01, 0xD5, // 1: PUSH 1
        0x0A, // 3: EQUALS
        0x01, 0x08, // 4: PUSH 8 (The new index for JUMPDEST)
        0x07, // 6: JUMPI
        0x10, // 7: REVERT
        0x05, // 8: JUMPDEST
        0x01, 0x02, // 9: PUSH 2
        0x01, 0x0A, // 11: PUSH 10
        0x0E, // 13: SEND
        0x00, // 14: HALT
    ];
    println!("\n--Running Transaction 2--");
    let mut vm2 = VM::new(program_instructions_2, 400, 213);
    match vm2.run(&global_storage, &global_balance_ledger) {
        Ok((gas, storage, balance_ledger)) => {
            global_storage.extend(storage.clone());
            println!("Successfully run");
            println!("Gas Used {gas}");
            println!("Storage {:?}", storage);
            println!("Global Storage: {:?}, ", global_storage);
            println!("Balance Ledger: {:?}", balance_ledger);
        }
        Err(gas) => {
            println!("Unsuccessfully run");
            println!("Gas Used {gas}");
            println!("Global Storage: {:?}, ", global_storage);
        }
    }
}
