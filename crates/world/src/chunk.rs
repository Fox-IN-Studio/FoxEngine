/// Chunk data (minimal)
pub struct Chunk {
    pub x: i32,
    pub z: i32,
}

impl Chunk {
    pub fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }

    /// Generate empty void chunk
    pub fn generate_void() -> Vec<u8> {
        // Minimal empty chunk data
        vec![0; 1024]
    }
}
