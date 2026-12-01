// Arithmetic Logic Unit

use crate::{adder::BitAdder8, subber::BitSubtractor8};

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

    pub fn execute(&self, operand_a: u8, operation: ALUOperation, operand_b: u8) -> u8 {
        match operation {
            ALUOperation::Add => BitAdder8::add(operand_a, operand_b).sum.value(),
            ALUOperation::Sub => BitSubtractor8::subtract(operand_a, operand_b)
                .difference
                .value(),
            _ => 42,
        }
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

    #[test]
    fn alu_adds_two_values() {
        let alu = ALU::new();

        let result = alu.execute(10, ALUOperation::Add, 5);

        assert_eq!(result, 15);
    }

    #[test]
    fn alu_adds_larger_values() {
        let alu = ALU::new();

        let result = alu.execute(100, ALUOperation::Add, 20);

        assert_eq!(result, 120);
    }

    #[test]
    fn alu_addition_wraps_at_eight_bits() {
        let alu = ALU::new();

        let result = alu.execute(255, ALUOperation::Add, 1);

        assert_eq!(result, 0);
    }

    #[test]
    fn alu_subtracts_two_values() {
        let alu = ALU::new();

        assert_eq!(alu.execute(7, ALUOperation::Sub, 3), 4);
    }
    #[test]
    fn alu_subtracts_two_values_wraps_at_8_bit() {
        let alu = ALU::new();

        assert_eq!(alu.execute(3, ALUOperation::Sub, 7), 252);
    }
    #[test]
    fn alu_subtracts_two_values_zero_zero() {
        let alu = ALU::new();

        assert_eq!(alu.execute(0, ALUOperation::Sub, 0), 0);
    }
}
