use crate::chunk::{Chunk, OpCode};

mod chunk;
mod debug;

fn main() {
    let mut chunk = Chunk::new();
    chunk.write_byte(OpCode::Return);

    debug::disassemble_chunk(chunk, "test chunk");
}
