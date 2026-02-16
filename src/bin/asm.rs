use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use corewar_project::{OP_TAB, PROG_NAME_LENGTH, COMMENT_LENGTH, COREWAR_EXEC_MAGIC};

struct Assembler {
    name: String,
    comment: String,
    instructions: Vec<Instruction>,
    labels: std::collections::HashMap<String, usize>,
    current_offset: usize,
}

#[derive(Debug)]
struct Instruction {
    opcode: u8,
    params: Vec<Param>,
    offset: usize,
    size: usize,
    has_pcode: bool,
    has_idx: bool,
}

#[derive(Debug, Clone)]
enum Param {
    Register(u8),
    Direct(DirectValue),
    Indirect(DirectValue),
}

#[derive(Debug, Clone)]
enum DirectValue {
    Integer(i32),
    Label(String),
}

impl Assembler {
    fn new() -> Self {
        Self {
            name: String::new(),
            comment: String::new(),
            instructions: Vec::new(),
            labels: std::collections::HashMap::new(),
            current_offset: 0,
        }
    }

    fn parse(&mut self, reader: impl BufRead) -> io::Result<()> {
        for line in reader.lines() {
            let line = line?;
            let line = line.split('#').next().unwrap().split(';').next().unwrap().trim();
            if line.is_empty() {
                continue;
            }

            if line.starts_with(".name") {
                self.name = line.split('"').nth(1).unwrap_or("").to_string();
            } else if line.starts_with(".description") {
                self.comment = line.split('"').nth(1).unwrap_or("").to_string();
            } else {
                let mut content = line;
                // Check if there's a label at the start
                if let Some(colon_idx) = content.find(':') {
                    // Ensure it's not part of a parameter like %:label
                    let prefix = &content[..colon_idx];
                    if !prefix.contains('%') && !prefix.contains(' ') && !prefix.contains(',') {
                        let label = prefix.trim().to_string();
                        self.labels.insert(label, self.current_offset);
                        content = content[colon_idx + 1..].trim();
                    }
                }
                if !content.is_empty() {
                    self.parse_line(content)?;
                }
            }
        }
        Ok(())
    }

    fn parse_line(&mut self, line: &str) -> io::Result<()> {
        let mut parts = line.split_whitespace();
        let name = parts.next().unwrap();

        let op = OP_TAB.iter().find(|o| o.name == name)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, format!("Unknown instruction: {} in line: {}", name, line)))?;

        let rest: String = parts.collect::<Vec<_>>().join("");
        let param_strs: Vec<&str> = rest.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();

        if param_strs.len() != op.nb_params {
             return Err(io::Error::new(io::ErrorKind::InvalidData, format!("Invalid number of parameters for {}", op.name)));
        }

        let mut params = Vec::new();
        let mut size = 1; // Opcode
        if op.has_pcode {
            size += 1;
        }

        for p_str in param_strs {
            let param = self.parse_param(p_str)?;
            size += self.param_size(&param, op.has_idx);
            params.push(param);
        }

        self.instructions.push(Instruction {
            opcode: op.opcode,
            params,
            offset: self.current_offset,
            size,
            has_pcode: op.has_pcode,
            has_idx: op.has_idx,
        });

        self.current_offset += size;
        Ok(())
    }

    fn parse_param(&self, p_str: &str) -> io::Result<Param> {
        if p_str.starts_with('r') {
            let reg = p_str[1..].parse::<u8>().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, format!("Invalid register: {}", p_str)))?;
            Ok(Param::Register(reg))
        } else if p_str.starts_with('%') {
            let val = &p_str[1..];
            if val.starts_with(':') {
                Ok(Param::Direct(DirectValue::Label(val[1..].to_string())))
            } else {
                let n = val.parse::<i32>().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, format!("Invalid direct value: {}", p_str)))?;
                Ok(Param::Direct(DirectValue::Integer(n)))
            }
        } else {
            if p_str.starts_with(':') {
                Ok(Param::Indirect(DirectValue::Label(p_str[1..].to_string())))
            } else {
                let n = p_str.parse::<i32>().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, format!("Invalid indirect value: {}", p_str)))?;
                Ok(Param::Indirect(DirectValue::Integer(n)))
            }
        }
    }

    fn param_size(&self, param: &Param, has_idx: bool) -> usize {
        match param {
            Param::Register(_) => 1,
            Param::Direct(_) => if has_idx { 2 } else { 4 },
            Param::Indirect(_) => 2,
        }
    }

    fn write_cor(&self, mut writer: impl Write) -> io::Result<()> {
        writer.write_all(&COREWAR_EXEC_MAGIC.to_be_bytes())?;

        let mut name_bytes = vec![0u8; PROG_NAME_LENGTH + 4];
        let name_src = self.name.as_bytes();
        let len = name_src.len().min(PROG_NAME_LENGTH);
        name_bytes[..len].copy_from_slice(&name_src[..len]);
        writer.write_all(&name_bytes)?;

        writer.write_all(&(self.current_offset as u32).to_be_bytes())?;

        let mut comment_bytes = vec![0u8; COMMENT_LENGTH + 4];
        let comment_src = self.comment.as_bytes();
        let len = comment_src.len().min(COMMENT_LENGTH);
        comment_bytes[..len].copy_from_slice(&comment_src[..len]);
        writer.write_all(&comment_bytes)?;

        for inst in &self.instructions {
            writer.write_all(&[inst.opcode])?;
            if inst.has_pcode {
                let mut pcode = 0u8;
                for (i, param) in inst.params.iter().enumerate() {
                    let bits = match param {
                        Param::Register(_) => 0b01,
                        Param::Direct(_) => 0b10,
                        Param::Indirect(_) => 0b11,
                    };
                    pcode |= bits << (6 - i * 2);
                }
                writer.write_all(&[pcode])?;
            }

            for param in &inst.params {
                match param {
                    Param::Register(r) => writer.write_all(&[*r])?,
                    Param::Direct(val) => {
                        let v = self.resolve_val(val, inst.offset)?;
                        if inst.has_idx {
                            writer.write_all(&(v as i16).to_be_bytes())?;
                        } else {
                            writer.write_all(&(v as i32).to_be_bytes())?;
                        }
                    }
                    Param::Indirect(val) => {
                        let v = self.resolve_val(val, inst.offset)?;
                        writer.write_all(&(v as i16).to_be_bytes())?;
                    }
                }
            }
        }
        Ok(())
    }

    fn resolve_val(&self, val: &DirectValue, inst_offset: usize) -> io::Result<i32> {
        match val {
            DirectValue::Integer(n) => Ok(*n),
            DirectValue::Label(name) => {
                let target = self.labels.get(name)
                    .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, format!("Undefined label: {}", name)))?;
                Ok((*target as i32) - (inst_offset as i32))
            }
        }
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file.s>", args[0]);
        std::process::exit(1);
    }

    let path = Path::new(&args[1]);
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut asm = Assembler::new();
    asm.parse(reader)?;

    let out_path = path.with_extension("cor");
    let out_file = File::create(out_path)?;
    asm.write_cor(out_file)?;

    Ok(())
}