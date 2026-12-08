use crate::VMAtom;

#[derive(Debug)]
#[derive(PartialEq)]
#[derive(Clone)]
pub enum RuntimeError {
    NoError,
    MismatchedAtomType,
    IllegalInstruction(u8),
    IllegalInstructionValue,
    RegisterOutOfBounds,
    ProgramOutOfBounds,
    MemoryOutOfBounds,
    InstructionPointerOutOfBounds,
    HeapOverflow,
    HeapUnderflow,
    HeapCrash,
    UnhandledInterrupt(u8),
    UnimplementedInterruptFunc(&'static str, VMAtom),    
    InterruptError(&'static str, VMAtom),
    DictionaryOutOfBound,
    AllocFailed,
    AllocFeatureRequired
}