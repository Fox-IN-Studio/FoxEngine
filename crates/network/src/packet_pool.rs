use bytes::BytesMut;
use crossbeam::queue::ArrayQueue;
use std::sync::Arc;

/// Memory pool for packet buffers
pub struct PacketPool {
    pool: Arc<ArrayQueue<BytesMut>>,
    capacity: usize,
}

impl PacketPool {
    pub fn new(size: usize, capacity: usize) -> Self {
        let pool = Arc::new(ArrayQueue::new(size));
        
        for _ in 0..size {
            let _ = pool.push(BytesMut::with_capacity(capacity));
        }

        Self { pool, capacity }
    }

    pub fn acquire(&self) -> BytesMut {
        self.pool.pop().unwrap_or_else(|| BytesMut::with_capacity(self.capacity))
    }

    pub fn release(&self, mut buffer: BytesMut) {
        buffer.clear();
        let _ = self.pool.push(buffer);
    }
}

impl Clone for PacketPool {
    fn clone(&self) -> Self {
        Self {
            pool: self.pool.clone(),
            capacity: self.capacity,
        }
    }
}
