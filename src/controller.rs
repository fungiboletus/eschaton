use crate::machine::*;

#[inline]
fn join_address(b: u8, cd: u8) -> u16 {
    ((b as u16) << 8) | (cd as u16)
}

fn main_switch(machine: &mut Machine) -> bool {
    let pc = machine.pc;
    let pcp1 = pc + 1;
    if pcp1 >= MEMORY_SIZE as u16 {
        panic!("PC out of bounds");
    }
    let ab = machine.memory[pc as usize];
    let cd = machine.memory[pcp1 as usize];
    // Advance to the next instruction before dispatch, so that jumps,
    // calls and skips can simply set/offset the PC.
    machine.pc += 2;
    let a = ab >> 4;
    let b = ab & 0xF;
    let c = cd >> 4;
    let d = cd & 0xF;

    match (a, b, c, d) {
        (0, 0, 0, 0) => {
            return false;
        }
        (0, 0, 0xE, 0) => clear_display(&mut machine.display, &mut machine.display_changed),
        (0, 0, 0xE, 0xE) => subroutine_return(&mut machine.stack, &mut machine.sp, &mut machine.pc),
        (1, _, _, _) => jump(&mut machine.pc, join_address(b, cd)),
        (2, _, _, _) => subroutine_call(
            &mut machine.stack,
            &mut machine.sp,
            &mut machine.pc,
            join_address(b, cd),
        ),
        (3, x, _, _) => skip_next_if_equal(&machine.registers, x, cd, &mut machine.pc),
        (4, x, _, _) => skip_next_if_not_equal(&machine.registers, x, cd, &mut machine.pc),
        (5, x, y, 0) => skip_next_if_matches(&machine.registers, x, y, &mut machine.pc),
        (6, x, _, _) => set_constant(&mut machine.registers, x, cd),
        (7, x, _, _) => add_constant(&mut machine.registers, x, cd),
        (8, x, y, 0) => assign(&mut machine.registers, x, y),
        (8, x, y, 1) => bitwise_or(&mut machine.registers, x, y),
        (8, x, y, 2) => bitwise_and(&mut machine.registers, x, y),
        (8, x, y, 3) => bitwise_xor(&mut machine.registers, x, y),
        (8, x, y, 4) => add(&mut machine.registers, x, y),
        (8, x, y, 5) => substract(&mut machine.registers, x, y),
        (8, x, _, 6) => shift_right(&mut machine.registers, x),
        (8, x, y, 7) => minus(&mut machine.registers, x, y),
        (8, x, _, 0xE) => shift_left(&mut machine.registers, x),
        (9, x, y, 0) => skip_next_if_not_matches(&machine.registers, x, y, &mut machine.pc),
        (0xA, _, _, _) => set_memory_index(&mut machine.i, join_address(b, cd)),
        (0xB, _, _, _) => v0_jump(&mut machine.pc, join_address(b, cd), &machine.registers),
        (0xC, x, _, _) => rand(&mut machine.rand, &mut machine.registers, x, cd),
        (0xD, x, y, n) => draw(
            &mut machine.display,
            &mut machine.display_changed,
            &mut machine.registers,
            x,
            y,
            n,
            machine.i,
            &machine.memory,
        ),
        (0xE, x, 9, 0xE) => {
            skip_if_key_pressed(&machine.keys, &machine.registers, x, &mut machine.pc)
        }
        (0xE, x, 0xA, 1) => {
            skip_if_key_not_pressed(&machine.keys, &machine.registers, x, &mut machine.pc)
        }
        (0xF, x, 0, 7) => get_delay_timer(machine.delay_timer, &mut machine.registers, x),
        (0xF, x, 0, 0xA) => get_key(
            &machine.keys,
            &mut machine.registers,
            x,
            &mut machine.key_wait,
        ),
        (0xF, x, 1, 5) => set_delay_timer(&machine.registers, x, &mut machine.delay_timer),
        (0xF, x, 1, 8) => set_sound_timer(&machine.registers, x, &mut machine.sound_timer),
        (0xF, x, 1, 0xE) => add_to_i(&machine.registers, x, &mut machine.i),
        (0xF, x, 2, 9) => load_sprite_address(&machine.registers, x, &mut machine.i),
        (0xF, x, 3, 3) => bcd(&machine.registers, x, machine.i, &mut machine.memory),
        (0xF, x, 5, 5) => {
            registers_dump(&machine.registers, x, &mut machine.i, &mut machine.memory)
        }
        (0xF, x, 6, 5) => {
            registers_load(&mut machine.registers, x, &mut machine.i, &machine.memory)
        }
        _ => panic!("Unknown instruction: {:X}{:X}{:X}{:X}", a, b, c, d),
    };

    true
}

pub(crate) fn cycle(machine: &mut Machine) -> bool {
    if !main_switch(machine) {
        return false;
    }
    if machine.key_wait {
        // Fx0A is waiting for a key; revert the pre-increment so we
        // re-execute the Fx0A instruction next cycle until a key is pressed.
        machine.pc -= 2;
    }
    true
}

pub(crate) fn handle_timers(machine: &mut Machine) {
    if machine.delay_timer > 0 {
        machine.delay_timer -= 1;
    }
    if machine.sound_timer > 0 {
        machine.sound_timer -= 1;
    }
}
