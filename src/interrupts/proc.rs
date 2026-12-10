use crate::{Storage, VMStringIndex, VirtMach, VMAtom, RuntimeError, interrupts::{ SoftInterrupt, SoftInterruptFunction }};

pub const NAME: &str = "proc";

pub const INDEX: u8 = 1;

pub const FUNCTIONS: [SoftInterruptFunction;8] = [
    SoftInterruptFunction { no:  0, name: "version",     arguments: 0, returns: 3, help: "Nodem version ()->(major,minor,revision)" },
    SoftInterruptFunction { no:  1, name: "atom_size",   arguments: 0, returns: 1, help: "Atom-size in bytes ()->(size)" },
    SoftInterruptFunction { no:  2, name: "mem_size",    arguments: 0, returns: 1, help: "Memory-size ()->(size)" },
    SoftInterruptFunction { no:  3, name: "stack_ptr",   arguments: 0, returns: 1, help: "Current address of stack pointer ()->(sp)" },
    SoftInterruptFunction { no:  4, name: "prog_cnt",    arguments: 0, returns: 1, help: "Current program pointer ()->(pc)" },
    SoftInterruptFunction { no:  5, name: "stack_ptr",   arguments: 0, returns: 1, help: "Current total cycle count ()->(cc)" },
    SoftInterruptFunction { no: 10, name: "run_via_no",  arguments: 1, returns: 0, help: "Make a request for a new program to be loaded and run by number (prg_no)->()" },
    SoftInterruptFunction { no: 11, name: "run_via_str", arguments: 1, returns: 0, help: "Make a request for a new program to be loaded and run by name (string_idx)->()" },    
];

pub struct Interrupt {}

impl <S: Storage> SoftInterrupt<S> for Interrupt {
    fn name(&self) -> &str {
        return NAME;
    }

    #[cfg(feature = "compile")]
    fn functions(&self) -> &'static [SoftInterruptFunction<'static>] where Self:Sized {
        return &FUNCTIONS;
    }

    fn call(&mut self, vm: &mut VirtMach<S>) {
        let op = vm.stack_pop();        
        match op {
            0  => { vm.stack_push(0); vm.stack_push(1); vm.stack_push(0); }            
            1  => { vm.stack_push(core::mem::size_of::<VMAtom>() as VMAtom); }
            2  => { vm.stack_push(crate::MEM_SIZE as VMAtom); }
            3  => { vm.stack_push(vm.processor.stack_ptr as VMAtom); }
            4  => { vm.stack_push(vm.processor.prog_cnt as VMAtom); }
            5  => { vm.stack_push(vm.cycle_cnt as VMAtom); }            
            10|11 => {
                match vm.prg_loader {
                    Some(loader) => {
                        match loader(if op == 10 { crate::ProgramRef::ByNumber(vm.stack_pop()) } else { crate::ProgramRef::ByName(vm.stack_pop() as VMStringIndex) }) {
                            Some(program) => { vm.load_program(program); }
                            _ => { vm.error = RuntimeError::ProgramNotFound; }
                        }
                    }
                    _ => { vm.error = RuntimeError::NoProgramLoader; }
                }
            }                        
            _  => { vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op); }
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ ATOM_ID, Program, ProgramRef, Runtime };

    // programs without bins and instructions are enough to tell them apart by their id
    static ONE: [u8; 2] = [ATOM_ID, 0];
    static TWO: [u8; 2] = [ATOM_ID, 0];
    static OTHER_ATOM: [u8; 2] = [ATOM_ID + 1, 0];

    /// number 1 and 2 are programs, 3 has the wrong atom size, anything else does not exist;
    /// the name indices are the same
    fn loader(request: ProgramRef) -> Option<Program<'static>> {
        let number = match request { ProgramRef::ByNumber(n) => n, ProgramRef::ByName(i) => i as VMAtom };
        match number {
            1 => Some(Program { source: 7, id: "one", data: &ONE }),
            2 => Some(Program { source: 8, id: "two", data: &TWO }),
            3 => Some(Program { source: 9, id: "other", data: &OTHER_ATOM }),
            _ => None
        }
    }

    /// Calls run_via_no (10) or run_via_str (11) with the one argument pushed; returns the vm and the stack depth
    fn call(op: VMAtom, arg: VMAtom, with_loader: bool) -> (VirtMach<'static>, usize) {
        let mut vm = VirtMach::new();
        if with_loader { vm.prg_loader = Some(loader); }
        let start = vm.processor.stack_ptr;
        vm.stack_push(arg);
        vm.stack_push(op);
        Interrupt {}.call(&mut vm);
        let depth = (vm.processor.stack_ptr as isize - start as isize).unsigned_abs();
        (vm, depth)
    }

    #[test]
    fn both_functions_take_one_argument() {
        for no in [10, 11] {
            let f = FUNCTIONS.iter().find(|f| f.no == no).unwrap();
            assert_eq!((f.arguments, f.returns), (1, 0), "{}", f.name);
        }
    }

    #[test]
    fn run_via_no_loads_the_program() {
        let (vm, depth) = call(10, 2, true);
        assert_eq!(vm.error, RuntimeError::NoError);
        assert_eq!((vm.program.id, vm.program.source), ("two", 8));
        assert!(vm.state == Runtime::Hlt);
        assert_eq!(depth, 0, "the argument is popped");
    }

    #[test]
    fn run_via_str_hands_over_the_string_index() {
        let (vm, depth) = call(11, 1, true);
        assert_eq!(vm.error, RuntimeError::NoError);
        assert_eq!(vm.program.id, "one");
        assert_eq!(depth, 0);
    }

    #[test]
    fn a_loaded_program_starts_fresh() {
        let mut vm = VirtMach::new();
        vm.prg_loader = Some(loader);
        vm.registers[3] = 42;
        vm.memory[0] = 17;
        vm.cycle_cnt = 99;
        vm.stack_push(1);
        vm.stack_push(10);
        Interrupt {}.call(&mut vm);
        assert_eq!((vm.registers[3], vm.memory[0], vm.cycle_cnt), (0, 0, 0));
    }

    #[test]
    fn unknown_program_is_an_error_and_keeps_the_current_one() {
        for op in [10, 11] {
            let mut vm = VirtMach::new();
            vm.prg_loader = Some(loader);
            vm.load_program(Program { source: 1, id: "current", data: &ONE });
            vm.stack_push(99);
            vm.stack_push(op);
            Interrupt {}.call(&mut vm);
            assert_eq!(vm.error, RuntimeError::ProgramNotFound, "op {}", op);
            assert_eq!(vm.program.id, "current", "op {}", op);
        }
    }

    #[test]
    fn without_a_loader_it_is_an_error() {
        for op in [10, 11] {
            let (vm, _) = call(op, 1, false);
            assert_eq!(vm.error, RuntimeError::NoProgramLoader, "op {}", op);
            assert_ne!(vm.program.id, "one");
        }
    }

    #[test]
    fn program_with_other_atom_size_is_rejected() {
        let (vm, _) = call(10, 3, true);
        assert_eq!(vm.error, RuntimeError::MismatchedAtomType);
        assert_ne!(vm.program.id, "other");
    }

    #[test]
    fn a_loader_can_be_replaced_or_removed() {
        let mut vm = VirtMach::new();
        vm.prg_loader = Some(loader);
        vm.prg_loader = None;
        vm.stack_push(1);
        vm.stack_push(10);
        Interrupt {}.call(&mut vm);
        assert_eq!(vm.error, RuntimeError::NoProgramLoader);
    }
}
