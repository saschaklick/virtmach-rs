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
    UnimplementedInterruptFunc(&'static str, u8),    
    InterruptError(&'static str, u8),
    DictionaryOutOfBound,
    AllocFailed,
    AllocFeatureRequired
}