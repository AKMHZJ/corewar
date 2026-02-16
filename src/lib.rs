pub const MEM_SIZE: usize = 4096;
pub const IDX_MOD: usize = 512;
pub const CHAMP_MAX_SIZE: usize = 682;

pub const REG_NUMBER: usize = 16;

pub const CYCLE_TO_DIE: i32 = 1536;
pub const CYCLE_DELTA: i32 = 50;
pub const NBR_LIVE: i32 = 21;
pub const MAX_CHECKS: i32 = 10;

pub const PROG_NAME_LENGTH: usize = 128;
pub const COMMENT_LENGTH: usize = 2048;
pub const COREWAR_EXEC_MAGIC: u32 = 0xea83f3;

pub const T_REG: u8 = 1;
pub const T_DIR: u8 = 2;
pub const T_IND: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamType {
    Register,
    Direct,
    Indirect,
}

pub struct Op {
    pub name: &'static str,
    pub nb_params: usize,
    pub params_type: &'static [u8],
    pub opcode: u8,
    pub nb_cycles: u32,
    pub has_pcode: bool,
    pub has_idx: bool,
}

pub const OP_TAB: [Op; 16] = [
    Op { name: "live", nb_params: 1, params_type: &[T_DIR], opcode: 1, nb_cycles: 10, has_pcode: false, has_idx: false },
    Op { name: "ld", nb_params: 2, params_type: &[T_DIR | T_IND, T_REG], opcode: 2, nb_cycles: 5, has_pcode: true, has_idx: false },
    Op { name: "st", nb_params: 2, params_type: &[T_REG, T_REG | T_IND], opcode: 3, nb_cycles: 5, has_pcode: true, has_idx: false },
    Op { name: "add", nb_params: 3, params_type: &[T_REG, T_REG, T_REG], opcode: 4, nb_cycles: 10, has_pcode: true, has_idx: false },
    Op { name: "sub", nb_params: 3, params_type: &[T_REG, T_REG, T_REG], opcode: 5, nb_cycles: 10, has_pcode: true, has_idx: false },
    Op { name: "and", nb_params: 3, params_type: &[T_REG | T_DIR | T_IND, T_REG | T_DIR | T_IND, T_REG], opcode: 6, nb_cycles: 6, has_pcode: true, has_idx: false },
    Op { name: "or", nb_params: 3, params_type: &[T_REG | T_DIR | T_IND, T_REG | T_DIR | T_IND, T_REG], opcode: 7, nb_cycles: 6, has_pcode: true, has_idx: false },
    Op { name: "xor", nb_params: 3, params_type: &[T_REG | T_DIR | T_IND, T_REG | T_DIR | T_IND, T_REG], opcode: 8, nb_cycles: 6, has_pcode: true, has_idx: false },
    Op { name: "zjmp", nb_params: 1, params_type: &[T_DIR], opcode: 9, nb_cycles: 20, has_pcode: false, has_idx: true },
    Op { name: "ldi", nb_params: 3, params_type: &[T_REG | T_DIR | T_IND, T_REG | T_DIR, T_REG], opcode: 10, nb_cycles: 25, has_pcode: true, has_idx: true },
    Op { name: "sti", nb_params: 3, params_type: &[T_REG, T_REG | T_DIR | T_IND, T_REG | T_DIR], opcode: 11, nb_cycles: 25, has_pcode: true, has_idx: true },
    Op { name: "fork", nb_params: 1, params_type: &[T_DIR], opcode: 12, nb_cycles: 800, has_pcode: false, has_idx: true },
    Op { name: "lld", nb_params: 2, params_type: &[T_DIR | T_IND, T_REG], opcode: 13, nb_cycles: 10, has_pcode: true, has_idx: false },
    Op { name: "lldi", nb_params: 3, params_type: &[T_REG | T_DIR | T_IND, T_REG | T_DIR, T_REG], opcode: 14, nb_cycles: 50, has_pcode: true, has_idx: true },
    Op { name: "lfork", nb_params: 1, params_type: &[T_DIR], opcode: 15, nb_cycles: 1000, has_pcode: false, has_idx: true },
    Op { name: "nop", nb_params: 1, params_type: &[T_REG], opcode: 16, nb_cycles: 2, has_pcode: true, has_idx: false },
];