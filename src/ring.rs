use core::array;

pub struct RingBuffer<const SIZE: usize, T: Default> {
    array: [T; SIZE],
    current_slot: usize,
    filled: bool,
}

impl<const SIZE: usize, T: Default> RingBuffer<SIZE, T> {
    pub fn new() -> Self {
        Self {
            array: array::from_fn(|_| Default::default()),
            current_slot: 0,
            filled: false,
        }
    }

    pub fn push(&mut self, element: T) {
        self.array[self.current_slot] = element;

        self.current_slot += 1;
        if self.current_slot >= SIZE {
            self.current_slot = 0;
        }
    }

    // pub fn iter_last

    pub fn filled(&self) -> bool {
        self.filled
    }
}
