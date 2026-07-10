use rand::{Rng, SeedableRng};

const STACK_SIZE: usize = 16;
pub(crate) type Stack = [u16; STACK_SIZE];

pub(crate) const MEMORY_SIZE: usize = 4096;
pub(crate) type Memory = [u8; MEMORY_SIZE];

const DISPLAY_ROWS: usize = 32;
const DISPLAY_COLS: usize = 64;
pub(crate) type Display = ndarray::Array2<bool>;

const REGISTERS_COUNT: usize = 16;
pub(crate) type Registers = [u8; REGISTERS_COUNT];

pub(crate) const KEYS_COUNT: usize = 16;
pub(crate) type Keys = [bool; KEYS_COUNT];

const CARRY_REGISTER: usize = 15;

pub(crate) type Rand = rand::rngs::ChaCha20Rng;

pub(crate) struct Machine {
    // 16 8 bits registers
    pub(crate) registers: Registers,

    // main memory: 4096 x 8 bits
    pub(crate) memory: Memory,

    // memory address, 16 bits
    pub(crate) i: u16,

    // program counter, 16 bits
    pub(crate) pc: u16,

    // 16 levels 16bits stack
    pub(crate) stack: Stack,

    // 8 bits stack pointer
    pub(crate) sp: u8,

    // 8 bits delay timer
    pub(crate) delay_timer: u8,

    // 8 bits sound timer
    pub(crate) sound_timer: u8,

    // 16 input keys
    pub(crate) keys: Keys,

    // Waiting for key
    pub(crate) key_wait: bool,

    // 64x32 monochrome display
    pub(crate) display: Display,

    // Set when the display content changed since the last render
    pub(crate) display_changed: bool,

    // Randomness
    pub(crate) rand: Rand,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            registers: [0; REGISTERS_COUNT],
            memory: [0; MEMORY_SIZE],
            i: 0,
            pc: 0x200,
            stack: [0; STACK_SIZE],
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
            keys: [false; KEYS_COUNT],
            key_wait: false,
            display: Display::default((DISPLAY_COLS, DISPLAY_ROWS)),
            display_changed: true,
            rand: Rand::from_seed([42_u8; 32]),
        }
    }
}

#[inline]
pub(crate) fn clear_display(display: &mut Display, display_changed: &mut bool) {
    display.fill(false);
    *display_changed = true;
}

#[inline]
pub(crate) fn subroutine_return(stack: &mut Stack, sp: &mut u8, pc: &mut u16) {
    *sp = sp.checked_sub(1).expect("Stack underflow!");
    *pc = stack[*sp as usize];
}

#[inline]
pub(crate) fn jump(pc: &mut u16, address: u16) {
    if address >= MEMORY_SIZE as u16 {
        panic!("Address out of bounds")
    }
    *pc = address;
}

#[inline]
pub(crate) fn subroutine_call(stack: &mut Stack, sp: &mut u8, pc: &mut u16, address: u16) {
    if *sp as usize >= STACK_SIZE {
        panic!("Stack overflow!");
    }
    stack[*sp as usize] = *pc;
    *sp += 1;
    if address >= MEMORY_SIZE as u16 {
        panic!("Address out of bounds")
    }
    *pc = address;
}

#[inline]
pub(crate) fn skip_next_if_equal(registers: &Registers, variable: u8, constant: u8, pc: &mut u16) {
    if registers[variable as usize] == constant {
        *pc += 2;
    }
}

#[inline]
pub(crate) fn skip_next_if_not_equal(
    registers: &Registers,
    variable: u8,
    constant: u8,
    pc: &mut u16,
) {
    if registers[variable as usize] != constant {
        *pc += 2;
    }
}

#[inline]
pub(crate) fn skip_next_if_matches(
    registers: &Registers,
    variable_a: u8,
    variable_b: u8,
    pc: &mut u16,
) {
    if registers[variable_a as usize] == registers[variable_b as usize] {
        *pc += 2;
    }
}

#[inline]
pub(crate) fn set_constant(registers: &mut Registers, variable: u8, constant: u8) {
    registers[variable as usize] = constant;
}

#[inline]
pub(crate) fn add_constant(registers: &mut Registers, variable: u8, constant: u8) {
    let register = &mut registers[variable as usize];
    *register = register.wrapping_add(constant);
}

#[inline]
pub(crate) fn assign(registers: &mut Registers, variable_a: u8, variable_b: u8) {
    registers[variable_a as usize] = registers[variable_b as usize];
}

#[inline]
pub(crate) fn bitwise_or(registers: &mut Registers, variable_a: u8, variable_b: u8) {
    registers[variable_a as usize] |= registers[variable_b as usize];
}

#[inline]
pub(crate) fn bitwise_and(registers: &mut Registers, variable_a: u8, variable_b: u8) {
    registers[variable_a as usize] &= registers[variable_b as usize];
}

#[inline]
pub(crate) fn bitwise_xor(registers: &mut Registers, variable_a: u8, variable_b: u8) {
    registers[variable_a as usize] ^= registers[variable_b as usize];
}

#[inline]
pub(crate) fn add(registers: &mut Registers, variable_a: u8, variable_b: u8) {
    let register_b = registers[variable_b as usize];
    let register_a = &mut registers[variable_a as usize];

    let (result, overflow) = register_a.overflowing_add(register_b);
    *register_a = result;
    registers[CARRY_REGISTER] = overflow as u8;
}

#[inline]
pub(crate) fn substract(registers: &mut Registers, variable_a: u8, variable_b: u8) {
    let register_b = registers[variable_b as usize];
    let register_a = &mut registers[variable_a as usize];

    let (result, overflow) = register_a.overflowing_sub(register_b);
    *register_a = result;
    registers[CARRY_REGISTER] = !overflow as u8;
}

#[inline]
pub(crate) fn shift_right(registers: &mut Registers, variable: u8) {
    let register = &mut registers[variable as usize];
    let least_significant_bit = *register & 1;
    *register >>= 1;
    registers[CARRY_REGISTER] = least_significant_bit;
}

#[inline]
pub(crate) fn minus(registers: &mut Registers, variable_a: u8, variable_b: u8) {
    let register_b = registers[variable_b as usize];
    let register_a = &mut registers[variable_a as usize];

    let (result, overflow) = register_b.overflowing_sub(*register_a);
    *register_a = result;
    registers[CARRY_REGISTER] = !overflow as u8;
}

#[inline]
pub(crate) fn shift_left(registers: &mut Registers, variable: u8) {
    let register = &mut registers[variable as usize];
    let most_significant_bit = *register >> 7;
    *register <<= 1;
    registers[CARRY_REGISTER] = most_significant_bit;
}

#[inline]
pub(crate) fn skip_next_if_not_matches(
    registers: &Registers,
    variable_a: u8,
    variable_b: u8,
    pc: &mut u16,
) {
    if registers[variable_a as usize] != registers[variable_b as usize] {
        *pc += 2;
    }
}

#[inline]
pub(crate) fn set_memory_index(i: &mut u16, address: u16) {
    *i = address;
}

#[inline]
pub(crate) fn v0_jump(pc: &mut u16, address: u16, registers: &Registers) {
    let jump_address = registers[0] as u16 + address;
    if jump_address >= MEMORY_SIZE as u16 {
        panic!("Address out of bounds")
    }
    *pc = jump_address;
}

#[inline]
pub(crate) fn rand(rand: &mut Rand, registers: &mut Registers, variable: u8, constant: u8) {
    let random_value = rand.next_u32() as u8;
    registers[variable as usize] = random_value & constant;
}

#[inline]
#[expect(clippy::too_many_arguments)]
pub(crate) fn draw(
    display: &mut Display,
    display_changed: &mut bool,
    registers: &mut Registers,
    variable_col: u8,
    variable_row: u8,
    nb_rows: u8,
    i: u16,
    memory: &Memory,
) {
    let (display_cols, display_rows) = display.dim();
    let start_col = registers[variable_col as usize] as usize;
    let start_row = registers[variable_row as usize] as usize;

    // Not sure if necessary, but found it so here it is in case it should be there
    //let col = col % display_cols;
    //let row = row % display_rows;

    let mut collision_detected = false;
    for row_increment in 0..nb_rows as usize {
        let current_row = start_row + row_increment;
        if current_row >= display_rows {
            break;
        }
        let sprite_address = i as usize + row_increment;
        if sprite_address >= MEMORY_SIZE {
            panic!("Sprite memory address out of bounds");
        }
        let sprite = memory[sprite_address];

        for col_increment in 0..8 {
            let current_col = start_col + col_increment;
            if current_col >= display_cols {
                break;
            }
            let pixel = &mut display[(current_col, current_row)];
            let previous_pixel = *pixel;
            let new_pixel = (sprite & (0x80 >> col_increment)) != 0;
            match (previous_pixel, new_pixel) {
                (false, true) => {
                    *pixel = true;
                    *display_changed = true;
                }
                (true, true) => {
                    collision_detected = true;
                    *pixel = false;
                    *display_changed = true;
                }
                _ => {}
            }
        }
    }

    registers[CARRY_REGISTER] = collision_detected as u8;
}

#[inline]
pub(crate) fn skip_if_key_pressed(keys: &Keys, registers: &Registers, variable: u8, pc: &mut u16) {
    let key_index = registers[variable as usize] as usize;
    if key_index >= KEYS_COUNT {
        panic!("Key index out of bounds");
    }
    if keys[key_index] {
        *pc += 2;
    }
}

#[inline]
pub(crate) fn skip_if_key_not_pressed(
    keys: &Keys,
    registers: &Registers,
    variable: u8,
    pc: &mut u16,
) {
    let key_index = registers[variable as usize] as usize;
    if key_index >= KEYS_COUNT {
        panic!("Key index out of bounds");
    }
    if !keys[key_index] {
        *pc += 2;
    }
}

#[inline]
pub(crate) fn get_delay_timer(delay_timer: u8, registers: &mut Registers, variable: u8) {
    registers[variable as usize] = delay_timer;
}

#[inline]
pub(crate) fn get_key(keys: &Keys, registers: &mut Registers, variable: u8, key_wait: &mut bool) {
    for (key_index, &pressed) in keys.iter().enumerate().take(KEYS_COUNT) {
        if pressed {
            registers[variable as usize] = key_index as u8;
            *key_wait = false;
            return;
        }
    }

    *key_wait = true;
}

#[inline]
pub(crate) fn set_delay_timer(registers: &Registers, variable: u8, delay_timer: &mut u8) {
    *delay_timer = registers[variable as usize];
}

#[inline]
pub(crate) fn set_sound_timer(registers: &Registers, variable: u8, sound_timer: &mut u8) {
    *sound_timer = registers[variable as usize];
}

#[inline]
pub(crate) fn add_to_i(registers: &Registers, variable: u8, i: &mut u16) {
    *i += registers[variable as usize] as u16;
}

#[inline]
pub(crate) fn load_sprite_address(registers: &Registers, variable: u8, i: &mut u16) {
    let sprite = registers[variable as usize] as u16;
    const FONT_START: u16 = 0x50;
    *i = FONT_START + sprite * 5;
}

#[inline]
pub(crate) fn bcd(registers: &Registers, variable: u8, i: u16, memory: &mut Memory) {
    if i as usize + 2 >= MEMORY_SIZE {
        panic!("Invalid memory address");
    }
    let value = registers[variable as usize];
    let hundreds = value / 100;
    let tens = (value / 10) % 10;
    let ones = value % 10;
    memory[i as usize] = hundreds;
    memory[i as usize + 1] = tens;
    memory[i as usize + 2] = ones;
}

#[inline]
pub(crate) fn registers_dump(
    registers: &Registers,
    up_to_register: u8,
    i: &mut u16,
    memory: &mut Memory,
) {
    let up_to_register = up_to_register as usize;
    if up_to_register >= REGISTERS_COUNT {
        panic!("Invalid register index");
    }
    if *i as usize + up_to_register >= MEMORY_SIZE {
        panic!("Invalid memory address");
    }
    for register_index in 0..=up_to_register {
        memory[*i as usize + register_index] = registers[register_index];
    }
    *i += up_to_register as u16 + 1;
}

#[inline]
pub(crate) fn registers_load(
    registers: &mut Registers,
    up_to_register: u8,
    i: &mut u16,
    memory: &Memory,
) {
    let up_to_register = up_to_register as usize;
    if up_to_register >= REGISTERS_COUNT {
        panic!("Invalid register index");
    }
    if *i as usize + up_to_register >= MEMORY_SIZE {
        panic!("Invalid memory address");
    }
    for register_index in 0..=up_to_register {
        registers[register_index] = memory[*i as usize + register_index];
    }
    *i += up_to_register as u16 + 1;
}
