use std::env;
use std::fs::File;
use std::io::{self, Read};
use corewar_project::{MEM_SIZE, REG_NUMBER, PROG_NAME_LENGTH, COMMENT_LENGTH, COREWAR_EXEC_MAGIC, OP_TAB, NBR_LIVE, MAX_CHECKS, CYCLE_DELTA, IDX_MOD, T_REG, T_DIR, T_IND};

#[derive(Clone, Debug)]
struct Process {
    registers: [i32; REG_NUMBER],
    pc: usize,
    carry: bool,
    last_live_cycle: i32,
    id: i32,
    wait_cycles: i32,
    opcode: Option<u8>,
}

struct Player {
    id: i32,
    name: String,
    comment: String,
    code: Vec<u8>,
}

struct VM {
    arena: [u8; MEM_SIZE],
    processes: Vec<Process>,
    players: Vec<Player>,
    cycles: i32,
    lives_since_last_check: i32,
    cycle_to_die: i32,
    cycles_since_last_check: i32,
    checks_without_decrement: i32,
    last_player_alive_id: i32,
    dump_cycle: Option<i32>,
}

impl VM {
    fn new() -> Self {
        Self {
            arena: [0; MEM_SIZE],
            processes: Vec::new(),
            players: Vec::new(),
            cycles: 0,
            lives_since_last_check: 0,
            cycle_to_die: corewar_project::CYCLE_TO_DIE,
            cycles_since_last_check: 0,
            checks_without_decrement: 0,
            last_player_alive_id: 0,
            dump_cycle: None,
        }
    }

    fn read_arena(&self, pos: usize, len: usize) -> i32 {
        let mut val = 0i32;
        for i in 0..len {
            val = (val << 8) | (self.arena[(pos + i) % MEM_SIZE] as i32);
        }
        if len == 2 {
            val as i16 as i32
        } else {
            val
        }
    }

    fn write_arena(&mut self, pos: usize, val: i32, len: usize) {
        for i in 0..len {
            self.arena[(pos + i) % MEM_SIZE] = ((val >> ((len - 1 - i) * 8)) & 0xFF) as u8;
        }
    }

    fn load_player(&mut self, path: &str, id: i32) -> io::Result<()> {
        let mut file = File::open(path)?;
        let mut magic_buf = [0u8; 4];
        file.read_exact(&mut magic_buf)?;
        let magic = u32::from_be_bytes(magic_buf);
        if magic != COREWAR_EXEC_MAGIC {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid magic number"));
        }

        let mut name_buf = [0u8; PROG_NAME_LENGTH + 4];
        file.read_exact(&mut name_buf)?;
        let name = String::from_utf8_lossy(&name_buf).trim_matches('\0').to_string();

        let mut size_buf = [0u8; 4];
        file.read_exact(&mut size_buf)?;
        let size = u32::from_be_bytes(size_buf) as usize;

        let mut comment_buf = [0u8; COMMENT_LENGTH + 4];
        file.read_exact(&mut comment_buf)?;
        let comment = String::from_utf8_lossy(&comment_buf).trim_matches('\0').to_string();

        let mut code = Vec::new();
        file.read_to_end(&mut code)?;

        self.players.push(Player { id, name, comment, code });
        self.last_player_alive_id = id;
        Ok(())
    }

    fn init_arena(&mut self) {
        let n = self.players.len();
        for (i, player) in self.players.iter().enumerate() {
            let pos = (i * MEM_SIZE) / n;
            let len = player.code.len().min(MEM_SIZE);
            for j in 0..len {
                self.arena[(pos + j) % MEM_SIZE] = player.code[j];
            }
            
            let mut registers = [0i32; REG_NUMBER];
            registers[0] = -player.id;
            
            self.processes.push(Process {
                registers,
                pc: pos,
                carry: false,
                last_live_cycle: 0,
                id: player.id,
                wait_cycles: 0,
                opcode: None,
            });
        }
    }

    fn run(&mut self) {
        while !self.processes.is_empty() {
            if let Some(dump) = self.dump_cycle {
                if self.cycles == dump {
                    self.dump_arena();
                    return;
                }
            }

            self.cycles += 1;
            self.cycles_since_last_check += 1;

            for i in (0..self.processes.len()).rev() {
                self.step_process(i);
            }

            if self.cycles_since_last_check >= self.cycle_to_die || self.cycle_to_die <= 0 {
                self.perform_check();
            }
        }

        let winner = self.players.iter().find(|p| p.id == self.last_player_alive_id);
        if let Some(p) = winner {
            println!("cycle {}: The winner is player {}: {}!", self.cycles, p.id, p.name);
        } else {
            println!("cycle {}: Nobody wins!", self.cycles);
        }
    }

    fn step_process(&mut self, proc_idx: usize) {
        let pc = self.processes[proc_idx].pc;
        if self.processes[proc_idx].wait_cycles == 0 {
            let opcode = self.arena[pc];
            if opcode >= 1 && opcode <= 16 {
                self.processes[proc_idx].opcode = Some(opcode);
                self.processes[proc_idx].wait_cycles = OP_TAB[(opcode - 1) as usize].nb_cycles as i32;
            } else {
                self.processes[proc_idx].pc = (pc + 1) % MEM_SIZE;
                return;
            }
        }

        if self.processes[proc_idx].wait_cycles > 0 {
            self.processes[proc_idx].wait_cycles -= 1;
        }

        if self.processes[proc_idx].wait_cycles == 0 {
            if let Some(opcode) = self.processes[proc_idx].opcode {
                self.execute_instruction(proc_idx, opcode);
                self.processes[proc_idx].opcode = None;
            }
        }
    }

    fn execute_instruction(&mut self, proc_idx: usize, opcode: u8) {
        let op = &OP_TAB[(opcode - 1) as usize];
        let mut pc = self.processes[proc_idx].pc;
        let start_pc = pc;
        pc = (pc + 1) % MEM_SIZE;

        let mut param_types = [0u8; 3];
        if op.has_pcode {
            let pcode = self.arena[pc];
            pc = (pc + 1) % MEM_SIZE;
            for i in 0..op.nb_params {
                let t = (pcode >> (6 - i * 2)) & 0b11;
                param_types[i] = match t {
                    0b01 => T_REG,
                    0b10 => T_DIR,
                    0b11 => T_IND,
                    _ => 0,
                };
            }
        } else {
            param_types[0] = op.params_type[0];
        }

        let mut params = [0i32; 3];
        let mut valid = true;

        for i in 0..op.nb_params {
            let t = param_types[i];
            if (t & op.params_type[i]) == 0 {
                valid = false;
            }
            match t {
                T_REG => {
                    let reg = self.arena[pc];
                    pc = (pc + 1) % MEM_SIZE;
                    if reg < 1 || reg > REG_NUMBER as u8 {
                        valid = false;
                    } else {
                        params[i] = reg as i32;
                    }
                }
                T_DIR => {
                    let len = if op.has_idx { 2 } else { 4 };
                    params[i] = self.read_arena(pc, len);
                    pc = (pc + len) % MEM_SIZE;
                }
                T_IND => {
                    params[i] = self.read_arena(pc, 2);
                    pc = (pc + 2) % MEM_SIZE;
                }
                _ => valid = false,
            }
        }

        if valid {
            self.apply_op(proc_idx, opcode, &params, &param_types, start_pc);
        }
        
        // Update PC only if it hasn't been changed by jump (zjmp)
        if opcode != 9 || !self.processes[proc_idx].carry {
             self.processes[proc_idx].pc = pc;
        }
    }

    fn get_param_val(&self, proc_idx: usize, val: i32, kind: u8, has_idx: bool, start_pc: usize) -> i32 {
        match kind {
            T_REG => self.processes[proc_idx].registers[(val - 1) as usize],
            T_DIR => val,
            T_IND => {
                let offset = if has_idx { val % (IDX_MOD as i32) } else { val };
                self.read_arena((start_pc as i32 + offset).rem_euclid(MEM_SIZE as i32) as usize, 4)
            }
            _ => 0,
        }
    }

    fn apply_op(&mut self, proc_idx: usize, opcode: u8, params: &[i32; 3], param_types: &[u8; 3], start_pc: usize) {
        match opcode {
            1 => { // live
                self.lives_since_last_check += 1;
                self.processes[proc_idx].last_live_cycle = self.cycles;
                let player_id = -params[0];
                if self.players.iter().any(|p| p.id == player_id) {
                    self.last_player_alive_id = player_id;
                }
            }
            2 => { // ld
                let val = self.get_param_val(proc_idx, params[0], param_types[0], true, start_pc);
                self.processes[proc_idx].registers[(params[1] - 1) as usize] = val;
                self.processes[proc_idx].carry = val == 0;
            }
            3 => { // st
                let val = self.processes[proc_idx].registers[(params[0] - 1) as usize];
                if param_types[1] == T_REG {
                    self.processes[proc_idx].registers[(params[1] - 1) as usize] = val;
                } else {
                    let offset = params[1] % (IDX_MOD as i32);
                    self.write_arena((start_pc as i32 + offset).rem_euclid(MEM_SIZE as i32) as usize, val, 4);
                }
            }
            4 => { // add
                let val = self.processes[proc_idx].registers[(params[0] - 1) as usize] + self.processes[proc_idx].registers[(params[1] - 1) as usize];
                self.processes[proc_idx].registers[(params[2] - 1) as usize] = val;
                self.processes[proc_idx].carry = val == 0;
            }
            5 => { // sub
                let val = self.processes[proc_idx].registers[(params[0] - 1) as usize] - self.processes[proc_idx].registers[(params[1] - 1) as usize];
                self.processes[proc_idx].registers[(params[2] - 1) as usize] = val;
                self.processes[proc_idx].carry = val == 0;
            }
            6 => { // and
                let v1 = self.get_param_val(proc_idx, params[0], param_types[0], true, start_pc);
                let v2 = self.get_param_val(proc_idx, params[1], param_types[1], true, start_pc);
                let val = v1 & v2;
                self.processes[proc_idx].registers[(params[2] - 1) as usize] = val;
                self.processes[proc_idx].carry = val == 0;
            }
            7 => { // or
                let v1 = self.get_param_val(proc_idx, params[0], param_types[0], true, start_pc);
                let v2 = self.get_param_val(proc_idx, params[1], param_types[1], true, start_pc);
                let val = v1 | v2;
                self.processes[proc_idx].registers[(params[2] - 1) as usize] = val;
                self.processes[proc_idx].carry = val == 0;
            }
            8 => { // xor
                let v1 = self.get_param_val(proc_idx, params[0], param_types[0], true, start_pc);
                let v2 = self.get_param_val(proc_idx, params[1], param_types[1], true, start_pc);
                let val = v1 ^ v2;
                self.processes[proc_idx].registers[(params[2] - 1) as usize] = val;
                self.processes[proc_idx].carry = val == 0;
            }
            9 => { // zjmp
                if self.processes[proc_idx].carry {
                    let offset = params[0] % (IDX_MOD as i32);
                    self.processes[proc_idx].pc = (start_pc as i32 + offset).rem_euclid(MEM_SIZE as i32) as usize;
                }
            }
            10 => { // ldi
                let v1 = self.get_param_val(proc_idx, params[0], param_types[0], true, start_pc);
                let v2 = self.get_param_val(proc_idx, params[1], param_types[1], true, start_pc);
                let offset = (v1 + v2) % (IDX_MOD as i32);
                let val = self.read_arena((start_pc as i32 + offset).rem_euclid(MEM_SIZE as i32) as usize, 4);
                self.processes[proc_idx].registers[(params[2] - 1) as usize] = val;
            }
            11 => { // sti
                let val = self.processes[proc_idx].registers[(params[0] - 1) as usize];
                let v1 = self.get_param_val(proc_idx, params[1], param_types[1], true, start_pc);
                let v2 = self.get_param_val(proc_idx, params[2], param_types[2], true, start_pc);
                let offset = (v1 + v2) % (IDX_MOD as i32);
                self.write_arena((start_pc as i32 + offset).rem_euclid(MEM_SIZE as i32) as usize, val, 4);
            }
            12 => { // fork
                let offset = params[0] % (IDX_MOD as i32);
                let mut new_proc = self.processes[proc_idx].clone();
                new_proc.pc = (start_pc as i32 + offset).rem_euclid(MEM_SIZE as i32) as usize;
                new_proc.wait_cycles = 0;
                new_proc.opcode = None;
                self.processes.push(new_proc);
            }
            13 => { // lld
                let val = self.get_param_val(proc_idx, params[0], param_types[0], false, start_pc);
                self.processes[proc_idx].registers[(params[1] - 1) as usize] = val;
                self.processes[proc_idx].carry = val == 0;
            }
            14 => { // lldi
                let v1 = self.get_param_val(proc_idx, params[0], param_types[0], true, start_pc);
                let v2 = self.get_param_val(proc_idx, params[1], param_types[1], true, start_pc);
                let offset = v1 + v2;
                let val = self.read_arena((start_pc as i32 + offset).rem_euclid(MEM_SIZE as i32) as usize, 4);
                self.processes[proc_idx].registers[(params[2] - 1) as usize] = val;
            }
            15 => { // lfork
                let offset = params[0];
                let mut new_proc = self.processes[proc_idx].clone();
                new_proc.pc = (start_pc as i32 + offset).rem_euclid(MEM_SIZE as i32) as usize;
                new_proc.wait_cycles = 0;
                new_proc.opcode = None;
                self.processes.push(new_proc);
            }
            16 => { // nop
                // Do nothing
            }
            _ => {}
        }
    }

    fn perform_check(&mut self) {
        self.checks_without_decrement += 1;
        
        let mut i = 0;
        while i < self.processes.len() {
            if self.cycles - self.processes[i].last_live_cycle >= self.cycle_to_die || self.cycle_to_die <= 0 {
                self.processes.remove(i);
            } else {
                i += 1;
            }
        }

        if self.lives_since_last_check >= NBR_LIVE || self.checks_without_decrement >= MAX_CHECKS {
            self.cycle_to_die -= CYCLE_DELTA;
            self.checks_without_decrement = 0;
        }

        self.lives_since_last_check = 0;
        self.cycles_since_last_check = 0;
    }

    fn dump_arena(&self) {
        for i in 0..MEM_SIZE {
            if i % 32 == 0 {
                if i > 0 { println!(); }
                print!("0x{:04x} : ", i);
            }
            print!("{:02x} ", self.arena[i]);
        }
        println!();
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} [-d N] <player1.cor> <player2.cor> ...", args[0]);
        return Ok(());
    }

    let mut vm = VM::new();
    let mut players_paths = Vec::new();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "-d" {
            if i + 1 < args.len() {
                vm.dump_cycle = Some(args[i+1].parse().unwrap_or(0));
            }
            i += 2;
            continue;
        }
        players_paths.push(&args[i]);
        i += 1;
    }

    for (idx, path) in players_paths.iter().enumerate() {
        vm.load_player(path, (idx + 1) as i32)?;
    }

    println!("For this match the players will be:");
    for player in &vm.players {
        println!("Player {} ({} bytes): {} ({})", player.id, player.code.len(), player.name, player.comment);
    }

    vm.init_arena();
    vm.run();

    Ok(())
}