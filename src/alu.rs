// Arithmetic Logic Unit

// mögliche operationen
#[derive(PartialEq, Eq, Debug)]
pub enum ALUOperation {
    Add,
    Sub,
    And,
    Orr,
    Xor,
    Not,
}

pub struct ALU;

impl ALU {
    pub fn new() -> Self {
        Self
    }
}

// ###############----- TDD -----#####################
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operation_equals_itself() {
        assert_eq!(ALUOperation::Add, ALUOperation::Add);
    }

    #[test]
    fn different_operations_are_not_equal() {
        assert_ne!(ALUOperation::Add, ALUOperation::Sub);
    }

    #[test]
    fn alu_can_be_created() {
        let _alu = ALU::new();
    }
}
