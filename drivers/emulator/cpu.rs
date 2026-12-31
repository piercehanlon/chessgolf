//! What a processor core and a machine offer each other. A new processor, such
//! as a Z80, is one more module with these two traits.

/// Memory and devices, as the processor sees them.
pub trait Bus {
    fn read(&mut self, address: u16) -> u8;
    fn write(&mut self, address: u16, value: u8);
}

pub trait Cpu {
    /// Runs one instruction and returns the cycles it took. An instruction that
    /// the processor's maker did not document is an error.
    fn step(&mut self, bus: &mut dyn Bus) -> Result<u32, String>;
    fn jump(&mut self, address: u16);
}
