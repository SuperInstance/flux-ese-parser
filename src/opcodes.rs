//! FLUX VM opcode definitions.
//! Based on the cuda-instruction-set ISA.

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opcode {
    Nop = 0x00,
    Halt = 0x01,
    LoadConst = 0x10,
    LoadReg = 0x11,
    StoreReg = 0x12,
    Cmp = 0x20,
    Jlt = 0x21,
    Jgt = 0x22,
    Jeq = 0x23,
    Jne = 0x24,
    Jmp = 0x25,
    Jle = 0x26,
    Jge = 0x27,
    Add = 0x30,
    Sub = 0x31,
    Mul = 0x32,
    Div = 0x33,
    ConfGet = 0x40,
    ConfSet = 0x41,
    ConfMul = 0x42,
    ConfAdd = 0x43,
    TrustCompare = 0x50,
    TrustFloor = 0x51,
    EnergyReport = 0x60,
    EnergyRead = 0x61,
    InstModulate = 0x70,
    InstQuery = 0x71,
    Delegate = 0x80,
    Reply = 0x81,
    ProcessTask = 0x82,
    ReadSensor = 0x90,
    SetupConst = 0xA0,
    // Pseudo-op for string storage
    StoreString = 0xF0,
}

/// Opcode mnemonics, spelled exactly as the FLUX instruction set spells them.
///
/// The enum variants follow Rust naming conventions (`Opcode::LoadConst`); these
/// associated constants keep the assembly mnemonic spelling (`Opcode::LOAD_CONST`)
/// available for callers that refer to the ISA by name.
impl Opcode {
    pub const NOP: Opcode = Opcode::Nop;
    pub const HALT: Opcode = Opcode::Halt;
    pub const LOAD_CONST: Opcode = Opcode::LoadConst;
    pub const LOAD_REG: Opcode = Opcode::LoadReg;
    pub const STORE_REG: Opcode = Opcode::StoreReg;
    pub const CMP: Opcode = Opcode::Cmp;
    pub const JLT: Opcode = Opcode::Jlt;
    pub const JGT: Opcode = Opcode::Jgt;
    pub const JEQ: Opcode = Opcode::Jeq;
    pub const JNE: Opcode = Opcode::Jne;
    pub const JMP: Opcode = Opcode::Jmp;
    pub const JLE: Opcode = Opcode::Jle;
    pub const JGE: Opcode = Opcode::Jge;
    pub const ADD: Opcode = Opcode::Add;
    pub const SUB: Opcode = Opcode::Sub;
    pub const MUL: Opcode = Opcode::Mul;
    pub const DIV: Opcode = Opcode::Div;
    pub const CONF_GET: Opcode = Opcode::ConfGet;
    pub const CONF_SET: Opcode = Opcode::ConfSet;
    pub const CONF_MUL: Opcode = Opcode::ConfMul;
    pub const CONF_ADD: Opcode = Opcode::ConfAdd;
    pub const TRUST_COMPARE: Opcode = Opcode::TrustCompare;
    pub const TRUST_FLOOR: Opcode = Opcode::TrustFloor;
    pub const ENERGY_REPORT: Opcode = Opcode::EnergyReport;
    pub const ENERGY_READ: Opcode = Opcode::EnergyRead;
    pub const INST_MODULATE: Opcode = Opcode::InstModulate;
    pub const INST_QUERY: Opcode = Opcode::InstQuery;
    pub const DELEGATE: Opcode = Opcode::Delegate;
    pub const REPLY: Opcode = Opcode::Reply;
    pub const PROCESS_TASK: Opcode = Opcode::ProcessTask;
    pub const READ_SENSOR: Opcode = Opcode::ReadSensor;
    pub const SETUP_CONST: Opcode = Opcode::SetupConst;
    pub const STORE_STRING: Opcode = Opcode::StoreString;

    pub fn to_byte(self) -> u8 {
        self as u8
    }
}
