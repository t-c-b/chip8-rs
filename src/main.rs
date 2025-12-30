// This is my first rust program okay, go easy if you're checking in from the future
 
use std::env::args;
use std::fs::File;
use std::io::Read;
use sdl2_sys::SDL_KeyCode;
use sdl2_sys::SDL_Scancode;

#[derive(std::fmt::Debug)]
enum Opcode {
    INVALID,
    CLS,
    RET,
    SYS(Address),
    JP(Address),
    CALL(Address),
    SEm(Immediate),
    SNEm(Immediate),
    SE(Binary),
    LDm(Immediate),
    ADDm(Immediate),
    LD(Binary),
    OR(Binary),
    AND(Binary),
    XOR(Binary),
    ADD(Binary),
    SUB(Binary),
    SHR(Binary),
    SUBN(Binary),
    SHL(Binary),
    SNE(Binary),
    LDI(Address),
    JPv0(Address),
    RND(Immediate),
    DRW(Ternary),
    SKP(Unary),
    SKNP(Unary),
    LDdt(Unary),
    LDk(Unary),
    LDDT(Unary),
    LDST(Unary),
    ADDI(Unary),
    LDF(Unary),
    LDB(Unary),
    LDIr(Unary),
    LDi(Unary),
}

fn read_be(m: &Machine, addr: u16) -> u16 {
    let i = addr as usize;
    u16::from_be_bytes([m.memory[i], m.memory[i+1]])
}
fn write_be(m: &mut Machine, addr: u16, val: u16) {
    let i = addr as usize;
    let bytes = u16::to_be_bytes(val);
    m.memory[i] = bytes[0];
    m.memory[i+1] = bytes[1];
}

fn fetch(state: &Machine) -> u16 {
    let i = state.pc as usize;
    u16::from_be_bytes([state.memory[i], state.memory[i+1]])
}

fn decode(inst: u16) -> Opcode {
    use Opcode::*;

    // todo, macroify the decoding automatically?
    match inst & 0xf000 {
        0x0000 => match inst {
            0x00e0 => { CLS }
            0x00ee => { RET }
            _ => { SYS(decode_address(inst)) }
        }
        0x1000 => { JP(decode_address(inst)) }
        0x2000 => { CALL(decode_address(inst)) }
        0x3000 => { SEm(decode_immediate(inst))}
        0x4000 => { SNEm(decode_immediate(inst)) }
        0x5000 => { SE(decode_binary(inst)) }
        0x6000 => { LDm(decode_immediate(inst)) }
        0x7000 => { ADDm(decode_immediate(inst)) }
        0x8000 => match inst & 0xf {
            0x0 => {LD(decode_binary(inst))}
            0x1 => {OR(decode_binary(inst))}
            0x2 => {AND(decode_binary(inst))}
            0x3 => {XOR(decode_binary(inst))}
            0x4 => {ADD(decode_binary(inst))}
            0x5 => {SUB(decode_binary(inst))}
            0x6 => {SHR(decode_binary(inst))}
            0x7 => {SUBN(decode_binary(inst))}
            0xe => {SHL(decode_binary(inst))}
            _ => { INVALID }
        }
        0x9000 => { SNE(decode_binary(inst)) }
        0xa000 => { LDI(decode_address(inst)) }
        0xb000 => { JPv0(decode_address(inst)) }
        0xc000 => { RND(decode_immediate(inst)) }
        0xd000 => { DRW(decode_ternary(inst)) }
        0xe000 => match inst & 0xff {
            0x9e => {SKP(decode_unary(inst))}
            0xa1 => {SKNP(decode_unary(inst))}
            _ => { INVALID }
        }
        0xf000 => match inst & 0xff {
            0x07 => {LDdt(decode_unary(inst))}
            0x0a => {LDk(decode_unary(inst))}
            0x15 => {LDDT(decode_unary(inst))}
            0x18 => {LDST(decode_unary(inst))}
            0x1e => {ADDI(decode_unary(inst))}
            0x29 => {LDF(decode_unary(inst))}
            0x33 => {LDB(decode_unary(inst))}
            0x55 => {LDIr(decode_unary(inst))}
            0x65 => {LDi(decode_unary(inst))}
            _ => { INVALID }
        }
        _ => { INVALID }
    }
}

fn immediate_apply<F>(m: &mut Machine, x: &Immediate, f:F) where F: FnOnce(u8, u8) -> u8 {
    m.vwrite(x.dst, f(m.vread(x.dst), x.imm))
}

fn overflow_immediate_apply<F>(m: &mut Machine, x: &Immediate, f:F) where F: FnOnce(u8, u8) -> (u8, bool) {
    let result = f(m.vread(x.dst), x.imm);
    m.vwrite(x.dst, result.0);
    m.vwrite(0xf, if result.1 {1} else {0});
}

fn binary_apply<F>(m: &mut Machine, x: &Binary, f:F) where F: FnOnce(u8, u8) -> u8 {
    m.vwrite(x.dst, f(m.vread(x.dst), m.vread(x.src)))
}

fn overflow_apply<F>(m: &mut Machine, x: &Binary, f:F, invert:bool) where F: FnOnce(u8, u8) -> (u8, bool) {
    let result = f(m.vread(x.dst), m.vread(x.src));
    m.vwrite(x.dst, result.0);
    m.vwrite(0xf, if result.1 ^ invert {1} else {0});
}

fn execute(instruction: Opcode, keys: &Keymap, m: &mut Machine) {
    use Opcode::*;

    match instruction {
        SYS(ref _x) => (),
        CLS => m.video = [0; 256],
        RET => { m.pc=read_be(m, m.sp); m.sp -= 2 },
        JP(ref x) => m.pc = x.addr,
        CALL(ref x) => {m.sp+=2; write_be(m, m.sp, m.pc); m.pc = x.addr},
        SEm(ref x) => m.pc += if m.vread(x.dst) == x.imm {2} else {0},
        SNEm(ref x) => m.pc += if m.vread(x.dst) != x.imm {2} else {0},
        SE(ref x) => m.pc += if m.vread(x.src) == m.vread(x.dst) {2} else {0},
        LDm(ref x) => m.vwrite(x.dst, x.imm),
        ADDm(ref x) => overflow_immediate_apply(m, x, |a,b| {a.overflowing_add(b)}), //m.vwrite(x.dst, m.vread(x.dst)+x.imm),
        LD(ref x) => binary_apply(m,x, |_dst,src| {src}),
        OR(ref x) => {binary_apply(m,x, |a,b| {a | b}); m.vwrite(0xf, 0);},
        AND(ref x) => {binary_apply(m,x, |a,b| {a & b}); m.vwrite(0xf, 0);},
        XOR(ref x) => {binary_apply(m,x, |a,b| {a ^ b}); m.vwrite(0xf, 0);},
        ADD(ref x) => overflow_apply(m,x, |a,b| {a.overflowing_add(b)}, false),
        SUB(ref x) => overflow_apply(m,x, |a,b| {a.overflowing_sub(b)}, true),
        SHR(ref x) => {
            let carry = m.vread(x.src) & 0x01;
            m.vwrite(x.dst, m.vread(x.src) >> 1);
            m.vwrite(0xf, carry);
        },
        SUBN(ref x) => overflow_apply(m,x, |a,b| {b.overflowing_sub(a)}, true),
        SHL(ref x) => {
            let carry = (m.vread(x.src) & 0x80) >> 7;
            m.vwrite(x.dst, m.vread(x.src) << 1);
            m.vwrite(0xf, carry);
        },
        SNE(ref x) => m.pc += if m.vread(x.src) != m.vread(x.dst) {2} else {0},
        LDI(ref x) => m.ireg = x.addr,
        JPv0(ref x) => m.pc = x.addr + (m.vread(0) as u16),
        RND(ref x) => m.vwrite(x.dst, fastrand::u8(..)),
        DRW(ref x) => draw(m, m.vread(x.dst), m.vread(x.src), x.nbl),
        SKP(ref x) => m.pc += if keys.down[m.vread(x.reg) as usize] {2} else {0},
        SKNP(ref x) => m.pc += if !keys.down[m.vread(x.reg) as usize] {2} else {0},
        LDdt(ref x) => m.vwrite(x.reg, m.delay),
        LDk(ref x) => m.polling_key_reg = x.reg,
        LDDT(ref x) => m.delay = x.reg, // change this naem
        LDST(ref x) => m.sound = x.reg,
        ADDI(ref x) => m.ireg += m.vread(x.reg) as u16,
        LDF(ref x) => m.ireg = (m.vread(x.reg) as u16)* 5,
        LDB(ref x) => {
            let i=m.ireg as usize;
            let v=m.vread(x.reg);
            m.memory[i..i+3].copy_from_slice(&[v/100, (v%100)/10, v%10])
        }, // BCD bullshit
        LDIr(ref x) => {
            let i = m.ireg as usize;
            m.memory[i..(i+x.reg as usize +1)].copy_from_slice(&m.regs[0..(x.reg as usize +1)]);
            m.ireg += 1+x.reg as u16;
        },
        LDi(ref x) => {
            let i = m.ireg as usize;
            m.regs[0..(x.reg as usize +1)].copy_from_slice(&m.memory[i..(i+x.reg as usize +1)]);
            m.ireg += 1+x.reg as u16;
        },
        INVALID => (),

    }

    // Increment PC if we didn't jump
    match instruction {
        JP(_x) => (),
        JPv0(_x) => (),
        CALL(_x) => (),
        //RET => (),
        _ => m.pc += 2,
    }
}

fn draw(m: &mut Machine, x: u8, y: u8, height:u8) {
    for idx in 0..height as usize {
        let j = y as usize % 32 + idx;
        let i = x as usize % 64 / 8;
        let sprite = m.memory[idx + m.ireg as usize];
        // Sprite byte aligned
        if x % 8 == 0 {
            let cell = &mut m.video[j % 32 * 8 + i];

            if sprite & *cell != 0 {m.regs[0xf] = 1;}

            *cell ^= sprite;
            //m.video[j% 32 * 8 + i] ^= sprite;
        }
        else {
            let left = sprite >> (x % 8);
            let right = sprite << (8 - x % 8);

            let cell_left = &mut m.video[j % 32 * 8 + i];
            if left & *cell_left != 0 {m.regs[0xf] = 1;}
            *cell_left ^= left;

            let cell_right = &mut m.video[j % 32 * 8 + if i==7 {0} else {i+1}];
            if right & *cell_right != 0 {m.regs[0xf] = 1;}
            *cell_right ^= right;
        }
    }
}

#[derive(std::fmt::Debug)]
struct Address {
    addr: u16
}

#[derive(std::fmt::Debug)]
struct Immediate {
    dst: u8,
    imm: u8,
}

#[derive(std::fmt::Debug)]
struct Unary {
    reg: u8,
}

#[derive(std::fmt::Debug)]
struct Binary {
    dst: u8,
    src: u8,
}

#[derive(std::fmt::Debug)]
struct Ternary {
    dst: u8,
    src: u8,
    nbl: u8,
}

// Decode helpers
fn decode_address(inst: u16) -> Address {
    Address {addr: inst & 0x0fff}
}

fn decode_unary(inst: u16) -> Unary {
    Unary {reg: ((inst & 0x0f00) >> 8) as u8}
}

fn decode_binary(inst: u16) -> Binary {
    Binary {
        dst: ((inst & 0x0f00) >> 8) as u8,
        src: ((inst & 0x00f0) >> 4) as u8,
    }
}

fn decode_immediate(inst: u16) -> Immediate {
    Immediate {
        dst: ((inst & 0x0f00) >> 8) as u8,
        imm: (inst & 0x00ff) as u8,
    }    
}

fn decode_ternary(inst: u16) -> Ternary {
    Ternary {
        dst: ((inst & 0x0f00) >> 8) as u8,
        src: ((inst & 0x00f0) >> 4) as u8,
        nbl: (inst & 0x000f) as u8,
    }
}

struct Machine {
    memory: [u8; 4096],
    regs: [u8; 16],
    ireg: u16,
    pc: u16,
    sp: u16,
    // Timers
    delay: u8,
    sound: u8,
    // Video Memory
    video: [u8; 256],
    // Non -register State
    polling_key_reg: u8,
}

struct Keymap {
    down: [bool; 16]
}
impl Keymap {
    fn default() -> Self {
        Keymap {down: [false; 16]}
    }
}

impl Machine {
    fn default() -> Self {
        let mut m = Machine {
            memory: [0; 4096],
            regs: [0;16],
            ireg: 0,
            pc: 0x200,
            sp: 0,
            delay: 0,
            sound: 0,
            video: [0;256],
            polling_key_reg: 16,
        };
        let font = [
            0xf0,0x90,0x90,0x90,0xf0, // 0
            0x20,0x60,0x20,0x20,0x70, // 1
            0xf0,0x10,0xf0,0x80,0xf0, // 2
            0xf0,0x10,0xf0,0x10,0xf0, // 3
            0x90,0x90,0xf0,0x10,0x10, // 4
            0xf0,0x80,0xf0,0x10,0xf0, // 5
            0xf0,0x80,0xf0,0x90,0xf0, // 6
            0xf0,0x10,0x20,0x40,0x40, // 7
            0xf0,0x90,0xf0,0x90,0xf0, // 8
            0xf0,0x90,0xf0,0x10,0xf0, // 9
            0xf0,0x90,0xf0,0x90,0x90, // A
            0xe0,0x90,0xe0,0x90,0xe0, // B
            0xf0,0x80,0x80,0x80,0xf0, // C
            0xe0,0x90,0x90,0x90,0xe0, // D
            0xf0,0x80,0xf0,0x80,0xf0, // E
            0xf0,0x80,0xf0,0x80,0x80, // F
        ];
        m.memory[..font.len()].copy_from_slice(&font);
        return m
    }

    fn vread(&self, v: u8) -> u8 {
        self.regs[v as usize]
    }

    fn vwrite(&mut self, v: u8, val: u8) {
        self.regs[v as usize] = val;
    }
}

// Keymap for Chip8
    // 1 2 3 C
    // 4 5 6 D
    // 7 8 9 E
    // A 0 B F

fn chip_to_sdl_keys(key: u8) -> SDL_Scancode {
    match key {
        0x0 => SDL_Scancode::SDL_SCANCODE_X,
        0x1 => SDL_Scancode::SDL_SCANCODE_1,
        0x2 => SDL_Scancode::SDL_SCANCODE_2,
        0x3 => SDL_Scancode::SDL_SCANCODE_3,
        0x4 => SDL_Scancode::SDL_SCANCODE_Q,
        0x5 => SDL_Scancode::SDL_SCANCODE_W,
        0x6 => SDL_Scancode::SDL_SCANCODE_E,
        0x7 => SDL_Scancode::SDL_SCANCODE_A,
        0x8 => SDL_Scancode::SDL_SCANCODE_S,
        0x9 => SDL_Scancode::SDL_SCANCODE_D,
        0xA => SDL_Scancode::SDL_SCANCODE_Z,
        0xB => SDL_Scancode::SDL_SCANCODE_C,
        0xC => SDL_Scancode::SDL_SCANCODE_4,
        0xD => SDL_Scancode::SDL_SCANCODE_R,
        0xE => SDL_Scancode::SDL_SCANCODE_F,
        0xF => SDL_Scancode::SDL_SCANCODE_V,
        _ => SDL_Scancode::SDL_SCANCODE_UNKNOWN,
    }
}

fn sdl_to_chip_keys(k: SDL_KeyCode) -> u8 {
    use SDL_KeyCode::*;
    match k {
        SDLK_x => 0x0 ,
        SDLK_1 => 0x1 ,
        SDLK_2 => 0x2 ,
        SDLK_3 => 0x3 ,
        SDLK_q => 0x4 ,
        SDLK_w => 0x5 ,
        SDLK_e => 0x6 ,
        SDLK_a => 0x7 ,
        SDLK_s => 0x8 ,
        SDLK_d => 0x9 ,
        SDLK_z => 0xA ,
        SDLK_c => 0xB ,
        SDLK_4 => 0xC ,
        SDLK_r => 0xD ,
        SDLK_f => 0xE ,
        SDLK_v => 0xF ,
        _ => 0x10,
    }
}

fn handle_keydown(k: SDL_KeyCode, m: &mut Machine, keys: &mut Keymap) {
    let key = sdl_to_chip_keys(k);
    println!("{}", key);
    if key != 0x10 {
        keys.down[key as usize] = true;
        if m.polling_key_reg != 0x10 {
            m.regs[m.polling_key_reg as usize] = key;
            m.polling_key_reg = 0x10;
        }
    }
}

fn main() {
    let mut state = Machine::default();
    let mut keys = Keymap::default();


    let path = args().last().unwrap();
    let mut f = File::open(path).unwrap();
    f.read(&mut state.memory[0x200..]).unwrap();

    while state.pc < 4096 {
        let opcode = fetch(&state);
        let instruction = decode(opcode);

        println!("{}: {:x} {:?}", state.pc, opcode, instruction);
        state.pc += 2;
    }
    state.pc = 0x200;

    use sdl2_sys::*;
    //use std::ffi::CStr;
    //
    let scale = 8;

    unsafe { // time to write C in rust :)
        // SDL Setup
        SDL_Init(SDL_INIT_VIDEO);
        let mut win = SDL_CreateWindow(
            c"chip8-rs".as_ptr(),
            0,
            0,
            64 * scale,
            32 * scale,
            0,
        );

        let renderer = SDL_CreateRenderer(win, -1, 0);

        let mut surface = SDL_CreateRGBSurfaceWithFormatFrom(
            state.video.as_mut_ptr() as *mut std::ffi::c_void,
            64,
            32,
            1,
            8, // pitch
            SDL_PixelFormatEnum::SDL_PIXELFORMAT_INDEX1MSB as u32
        );
        ////println!("{}", (*surface).pixels as usize);
        //panic!();

        let colors = [SDL_Color {r:0,g:0,b:0,a:255}, SDL_Color{r:255,g:255,b:255,a:255}];
        SDL_SetPaletteColors((*(*surface).format).palette, &colors as *const SDL_Color, 0, 2);

        // Main Loop
        let mut running = true;
        while running {
            let opcode = fetch(&state);
            let instruction = decode(opcode);

            //println!("PC:{} SP:{}", state.pc, state.sp);
            //println!("{:?}", state.video);
            
            // move key handling in here?
            if state.polling_key_reg == 0x10 {
                execute(instruction, &keys, &mut state);
            }

            // you have to initialize just because okay trust me im the compiler
            let mut e = SDL_Event { type_: SDL_EventType::SDL_FIRSTEVENT as u32 };
            while SDL_PollEvent(&mut e) != 0 {
                use SDL_EventType::*;
                // this is how you do type punning :)
                use std::mem::transmute;
                match transmute::<_, SDL_EventType> (e.type_) {
                    SDL_QUIT => running = false,
                    SDL_KEYDOWN => handle_keydown(
                        transmute::<_, SDL_KeyCode>(e.key.keysym.sym),
                        &mut state,
                        &mut keys
                    ),
                    _ => (),
                }
            }

            let mut len = 0;
            let key_ptr = SDL_GetKeyboardState(&mut len as *mut i32);
            let keydown = std::slice::from_raw_parts(key_ptr, len as usize);

            if keydown[SDL_Scancode::SDL_SCANCODE_ESCAPE as usize] == 1 {running=false;}
            for i in 0..16 {
                keys.down[i] = if keydown[chip_to_sdl_keys(i as u8) as usize] == 1 {true} else {false}
            }

            let texture = SDL_CreateTextureFromSurface(renderer,surface);
            SDL_RenderCopy(renderer, texture, std::ptr::null(), std::ptr::null());
            SDL_RenderPresent(renderer);
            SDL_DestroyTexture(texture);

            SDL_Delay(1);
            if state.delay > 0 {
                SDL_Delay(16 * state.delay as u32);
                state.delay = 0;
            }
        }
    }
}
