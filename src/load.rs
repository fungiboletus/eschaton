pub(crate) fn load_rom(memory: &mut [u8; 4096]) -> color_eyre::Result<()> {
    const START_PC: usize = 0x200;
    let rom: &'static [u8] = include_bytes!("../rom.ch8");
    let rom_len = rom.len();
    memory[START_PC..START_PC + rom_len].copy_from_slice(rom);
    // set zeros for the remaining part of the memory
    memory[START_PC + rom_len..].fill(0);
    Ok(())
}
