# Corewar Project Guide: Rust Implementation

This document explains how the Assembler and Virtual Machine were built, why specific technical choices were made, and how you can run and test the project.

## 1. Project Architecture

The project is split into three main parts:
- **`src/lib.rs`**: The "Source of Truth". It contains all constants (Memory size, Cycle deltas) and the `OP_TAB` (Instruction Set) shared by both the Assembler and the VM.
- **`src/bin/asm.rs`**: The Assembler. Converts human-readable `.s` files into binary `.cor` files.
- **`src/bin/corewar.rs`**: The Virtual Machine. The "Arena" where players fight.

---

## 2. The Assembler (`asm`)

### How it Works:
1. **Lexing/Parsing**: It reads the `.s` file line-by-line. It strips comments (`#` or `;`) and identifies headers (`.name`, `.description`).
2. **Label Collection**: As it reads instructions, it keeps track of the byte-offset of every label (e.g., `hello:`).
3. **Encoding**: It converts instructions into binary.
    - **Opcode**: 1 byte (e.g., `live` is `0x01`).
    - **Pcode**: 1 byte (optional). Tells the VM if parameters are Registers, Direct, or Indirect.
    - **Parameters**: Encoded as Big-Endian (required by subject). 
4. **Label Resolution**: When an instruction uses a label (like `zjmp %:hello`), the assembler calculates the *relative distance* (Target Offset - Current Instruction Offset) and writes that number into the binary.

### Why we did this:
- **Big-Endian**: Standard for network and cross-platform binary formats.
- **Two-Pass Approach**: We calculate offsets first so that when we write the binary, we already know where every label points, even if the label is defined further down in the file.

---

## 3. The Virtual Machine (`corewar`)

### The Arena:
The VM uses a 4096-byte array. It is **circular**: if a process moves past index 4095, it wraps around to 0.

### The Execution Loop:
1. **Load Players**: Players are placed in the arena, evenly spaced.
2. **Cycles**: The VM runs in "cycles".
3. **Instruction Timing**: Each instruction has a `wait_cycles` cost (e.g., `fork` takes 800 cycles). The VM "waits" until the timer hits zero before actually executing the logic.
4. **The "Cycle to Die"**: Every few cycles, the VM performs a "check". Any process that hasn't executed a `live` instruction since the last check is killed.
    - If there are many `live` signals, or after several checks, the `CYCLE_TO_DIE` decreases, making the game faster and deadlier.

### Why we did this:
- **Determinism**: We execute processes in the specific order required (last player loaded goes first) to ensure the game result is always the same for the same inputs.
- **Memory Safety**: By using `rem_euclid(MEM_SIZE)`, we guarantee the VM never crashes due to an "Out of Bounds" memory access.

---

## 4. How to Run & Test

### Step 1: Build the Project
Compile both the Assembler and the VM:
```bash
cargo build --release
```

### Step 2: Assemble a Player
Take the `ameba.s` file and compile it:
```bash
./target/release/asm ameba.s
```
**What to look for**: You should see a new file `ameba.cor`. If you run `hexdump -C ameba.cor`, you will see the binary structure (Magic number, Name, Description, and then the Opcodes).

### Step 3: Run the VM
Start a battle with the compiled player:
```bash
./target/release/corewar ameba.cor
```
**Expected Output**:
- A welcome message listing the players.
- A winner message: `cycle 57955: The winner is player 1: ameba!`

### Step 4: Memory Dump (Debugging)
To see exactly what the memory looks like at a specific cycle:
```bash
./target/release/corewar -d 10 ameba.cor
```
**What you should see**: A hexadecimal dump of the 4096 bytes. The first few bytes will be the `ameba` code, and the rest will be `00` (unless you have multiple players).

---

## 5. Summary of Tasks Completed
- [x] **Project Setup**: Initialized Rust workspace and shared constants.
- [x] **Assembler Core**: Implemented parsing, label resolution, and big-endian encoding.
- [x] **VM Core**: Implemented the circular arena and process scheduling.
- [x] **Instruction Set**: Implemented all 16 operations (live, ld, st, add, sub, and, or, xor, zjmp, ldi, sti, fork, lld, lldi, lfork, nop).
- [x] **Game Rules**: Implemented Cycle-to-Die logic and winner detection.
- [x] **CLI Features**: Added the `-d` (dump) flag for debugging.
