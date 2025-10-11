use std::ops::Index;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpCode {
    Return,
}

impl From<OpCode> for u8 {
    fn from(op_code: OpCode) -> Self {
        op_code as u8
    }
}

impl TryFrom<u8> for OpCode {
    type Error = u8;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(OpCode::Return),
            value => Err(value),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    code: Vec<u8>,
}

impl Chunk {
    pub fn new() -> Self {
        Self { code: Vec::new() }
    }

    pub fn write_byte(&mut self, byte: impl Into<u8>) {
        self.code.push(byte.into());
    }

    pub fn len(&self) -> usize {
        self.code.len()
    }
}

impl Index<usize> for Chunk {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        &self.code[index]
    }
}
