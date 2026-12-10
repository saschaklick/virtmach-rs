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
    InterruptError(&'static str, VMAtom, &'static str),
    DictionaryOutOfBound,
    AllocFailed,
    AllocFeatureRequired,
    NoProgramLoader,
    ProgramNotFound
}

/// The messages of RuntimeError::InterruptError. Every message takes flash on a microcontroller, so
/// without the feature detailed_errors the messages of a kind share one short text, the function
/// number and the interrupt name say which argument. With it each has its detailed text.
pub mod msg {
    macro_rules! message {
        ($name:ident, $short:expr, $detailed:literal) => {
            #[cfg(feature = "detailed_errors")]
            pub const $name: &str = $detailed;
            #[cfg(not(feature = "detailed_errors"))]
            pub const $name: &str = $short;
        };
    }

    /// An invalid pin, port or other resource
    pub const INV_RESC: &str = "inv_resc";
    /// An invalid argument: out of the allowed values, an unsupported combination
    pub const INV_ARG: &str = "inv_arg";
    /// A negative value where only positive ones are allowed
    pub const NEG_VAL: &str = "neg_val";
    /// A value that is past the end of what the target can hold
    pub const RANGE: &str = "range";
    /// The function needs a setup call or configuration that was not done
    pub const REQ_SETUP: &str = "req_setup";
    /// Division or modulo by zero
    pub const ZERO_DIV: &str = "zero_div";
    /// Loading a new program
    pub const PRG_LOAD: &str = "prg_load";

    message!(PORT_ZERO, INV_RESC, "port must be 0");
    message!(PORT_RANGE, INV_RESC, "port out of range");
    message!(PIN_PORT_RANGE, INV_RESC, "pin or port out of range");
    message!(PIN_RANGE, INV_RESC, "pin out of range");
    message!(PWM_PIN, INV_RESC, "pin out of range, not set up or value out of range");
    message!(MODE_PULL, INV_ARG, "mode or pull out of range");
    message!(BAUD_CONFIG, INV_ARG, "baud rate or config not supported");
    message!(INDEX_RANGE, INV_ARG, "index out of range");
    message!(I2C_SETUP_ARGS, INV_ARG, "port must be 0 and the speed above 0");
    message!(NEG_LENGTH, NEG_VAL, "negative length");
    message!(NEG_START_LENGTH, NEG_VAL, "start or length negative");
    message!(NEG_TICK, NEG_VAL, "tick negative");
    message!(READ_LENGTH, RANGE, "read length out of buffer");
    message!(INTERVAL, RANGE, "interval negative or too long");
    message!(NOT_SETUP_CALLED, REQ_SETUP, "setup was not called");
    message!(PIN_NOT_SETUP, REQ_SETUP, "pin not set up or value out of range");
    message!(I2C_NOT_READY, REQ_SETUP, "port must be 0, device 0-127 and setup called first");
    message!(ZERO_DIVISION, ZERO_DIV, "division by zero");
    message!(ZERO_MODULO, ZERO_DIV, "modulo by zero");
    message!(NO_LOADER, PRG_LOAD, "no program loader set");
    message!(PRG_NOT_FOUND, PRG_LOAD, "program not found");
}
