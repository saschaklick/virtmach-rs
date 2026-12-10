use crate::{Storage,  VirtMach, VMAtom, RuntimeError, interrupts::{ SoftInterrupt, SoftInterruptFunction }};
use crate::{ ProgramLoad, VMStringIndex };

pub const NAME: &str = "proc";

pub const INDEX: u8 = 1;

pub const FUNCTIONS: [SoftInterruptFunction;8] = [
    SoftInterruptFunction { no:  0, name: "version",     arguments: 0, returns: 3, help: "Nodem version ()->(major,minor,revision)" },
    SoftInterruptFunction { no:  1, name: "atom_size",   arguments: 0, returns: 1, help: "Atom-size in bytes ()->(size)" },
    SoftInterruptFunction { no:  2, name: "mem_size",    arguments: 0, returns: 1, help: "Memory-size ()->(size)" },
    SoftInterruptFunction { no:  3, name: "stack_ptr",   arguments: 0, returns: 1, help: "Current address of stack pointer ()->(sp)" },
    SoftInterruptFunction { no:  4, name: "prog_cnt",    arguments: 0, returns: 1, help: "Current program pointer ()->(pc)" },
    SoftInterruptFunction { no:  5, name: "stack_ptr",   arguments: 0, returns: 1, help: "Current total cycle count ()->(cc)" },
    SoftInterruptFunction { no: 10, name: "run_via_no",  arguments: 2, returns: 0, help: "Make a request for a new program to be loaded and run by number; when call is set, return to the caller from the callee with results on the stack (prg_no, call)->()" },
    SoftInterruptFunction { no: 11, name: "run_via_str", arguments: 2, returns: 0, help: "Make a request for a new program to be loaded and run by name (string_idx, call)->()" },    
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
            10 => { vm.prog_load = ProgramLoad::ByNumber(vm.stack_pop(), vm.stack_pop() != 0); vm.state = crate::Runtime::Stp; }            
            11 => { vm.prog_load = ProgramLoad::ByName(vm.stack_pop() as VMStringIndex, vm.stack_pop() != 0); vm.state = crate::Runtime::Stp; }
            _  => { vm.error = RuntimeError::UnimplementedInterruptFunc(NAME, op); }
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ ProgramLoad, Runtime };

    /// Calls run_via_no (10) or run_via_str (11) with the arguments given the way the compiler pushes them,
    /// so the first one is popped first. Returns the vm and by how many atoms the stack grew.
    fn request(op: VMAtom, args: &[VMAtom]) -> (VirtMach<'static>, isize) {
        let mut vm = VirtMach::new();
        let start = vm.processor.stack_ptr as isize;
        for arg in args.iter().rev() { vm.stack_push(*arg); }
        vm.stack_push(op);
        Interrupt {}.call(&mut vm);
        let depth = start - vm.processor.stack_ptr as isize;
        (vm, -depth)
    }

    #[test]
    fn both_functions_take_a_number_and_the_call_flag() {
        for no in [10, 11] {
            let f = FUNCTIONS.iter().find(|f| f.no == no).unwrap();
            assert_eq!((f.arguments, f.returns), (2, 0), "{}", f.name);
        }
    }

    #[test]
    fn no_request_is_pending_at_the_start() {
        let vm = VirtMach::new();
        assert!(matches!(vm.prog_load, ProgramLoad::None));
    }

    #[test]
    fn run_via_no_requests_the_program_number() {
        let (vm, depth) = request(10, &[7, 0]);
        assert!(matches!(vm.prog_load, ProgramLoad::ByNumber(7, false)), "{:?}", vm.prog_load);
        assert_eq!(depth, 0, "both arguments are popped");
        assert_eq!(vm.error, RuntimeError::NoError);
    }

    #[test]
    fn run_via_str_requests_the_string_index() {
        let (vm, depth) = request(11, &[3, 0]);
        assert!(matches!(vm.prog_load, ProgramLoad::ByName(3, false)), "{:?}", vm.prog_load);
        assert_eq!(depth, 0);
        assert_eq!(vm.error, RuntimeError::NoError);
    }

    #[test]
    fn any_nonzero_call_flag_is_a_call() {
        for flag in [1, 2, -1] {
            let (vm, _) = request(10, &[4, flag]);
            assert!(matches!(vm.prog_load, ProgramLoad::ByNumber(4, true)), "flag {}: {:?}", flag, vm.prog_load);
            let (vm, _) = request(11, &[4, flag]);
            assert!(matches!(vm.prog_load, ProgramLoad::ByName(4, true)), "flag {}: {:?}", flag, vm.prog_load);
        }
    }

    #[test]
    fn a_request_stops_the_vm() {
        for op in [10, 11] {
            let (vm, _) = request(op, &[1, 0]);
            assert_eq!(vm.state, Runtime::Stp, "op {}", op);
        }
    }

    #[test]
    fn a_request_does_not_touch_the_loaded_program_or_the_registers() {
        let mut vm = VirtMach::new();
        vm.registers[2] = 5;
        vm.memory[0] = 9;
        vm.stack_push(0);
        vm.stack_push(1);
        vm.stack_push(10);
        Interrupt {}.call(&mut vm);
        assert_eq!((vm.registers[2], vm.memory[0]), (5, 9));
        assert_eq!(vm.program.id, crate::Program::EMPTY.id);
    }

    #[test]
    fn a_newer_request_replaces_the_pending_one() {
        let mut vm = VirtMach::new();
        for (op, no) in [(10, 1), (11, 2)] {
            vm.stack_push(0);
            vm.stack_push(no);
            vm.stack_push(op);
            Interrupt {}.call(&mut vm);
        }
        assert!(matches!(vm.prog_load, ProgramLoad::ByName(2, false)), "{:?}", vm.prog_load);
    }

    #[test]
    fn stepping_with_a_pending_request_is_an_interrupt_error_without_a_loader() {
        for op in [10, 11] {
            let (mut vm, _) = request(op, &[1, 0]);
            vm.state = Runtime::Run;
            vm.step(&mut []);
            // the function number is not checked, see the note in the test below
            assert!(matches!(vm.error, RuntimeError::InterruptError(NAME, _, crate::errors::msg::NO_LOADER)), "op {}: {:?}", op, vm.error);
            assert_eq!(vm.state, Runtime::Err, "op {}", op);
        }
    }

    #[test]
    fn the_error_names_the_proc_interrupt_and_function() {
        let (mut vm, _) = request(10, &[1, 0]);
        vm.state = Runtime::Run;
        vm.step(&mut []);
        assert_eq!(vm.error, RuntimeError::InterruptError(NAME, 10, crate::errors::msg::NO_LOADER));
    }

    #[test]
    fn stepping_without_a_request_is_no_error() {
        let mut vm = VirtMach::new();
        vm.step(&mut []);
        assert_eq!(vm.error, RuntimeError::NoError);
        assert!(matches!(vm.prog_load, ProgramLoad::None));
    }

    #[test]
    fn run_returns_when_the_request_stops_the_vm_before_the_error_is_raised() {
        // the interrupt ends the run loop by setting Stp, so only a step that follows reports the missing loader
        let (mut vm, _) = request(10, &[1, 0]);
        vm.run(16, &mut []);
        assert_eq!(vm.state, Runtime::Stp);
        assert_eq!(vm.error, RuntimeError::NoError);
    }
}
