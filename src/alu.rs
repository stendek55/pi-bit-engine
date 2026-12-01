// Arithmetic Logic Unit

use crate::{BitByte, adder::BitAdder8, subber::BitSubtractor8};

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
            ALUOperation::And => {
                (BitByte::new(operand_a).bitwise_and(BitByte::new(operand_b))).value()
            }
            ALUOperation::Orr => {
                (BitByte::new(operand_a).bitwise_or(BitByte::new(operand_b))).value()
            }
            ALUOperation::Xor => {
                (BitByte::new(operand_a).bitwise_xor(BitByte::new(operand_b))).value()
            }
            ALUOperation::Not => BitByte::new(operand_a).bitwise_not().value(),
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

    #[test]
    fn alu_and_returns_bitwise_and_of_two_values() {
        let alu = ALU::new();
        let result = alu.execute(0b1100_1010, ALUOperation::And, 0b1010_1100);
        assert_eq!(result, 0b1000_1000);
    }

    #[test]
    fn alu_and_with_zero_returns_zero() {
        let alu = ALU::new();
        let result = alu.execute(0b1111_1111, ALUOperation::And, 0b0000_0000);
        assert_eq!(result, 0);
    }

    #[test]
    fn alu_and_with_all_bits_set_returns_other_operand() {
        let alu = ALU::new();
        let result = alu.execute(0b1010_0101, ALUOperation::And, 0b1111_1111);
        assert_eq!(result, 0b1010_0101);
    }

    #[test]
    fn alu_or_returns_bitwise_or_of_two_values() {
        let alu = ALU::new();
        let result = alu.execute(0b1100_1010, ALUOperation::Orr, 0b1010_1100);
        assert_eq!(result, 0b1110_1110);
    }

    #[test]
    fn alu_or_with_zero_returns_other_operand() {
        let alu = ALU::new();
        let result = alu.execute(0b1010_0101, ALUOperation::Orr, 0b0000_0000);
        assert_eq!(result, 0b1010_0101);
    }

    #[test]
    fn alu_or_with_all_bits_set_returns_all_bits_set() {
        let alu = ALU::new();
        let result = alu.execute(0b1010_0101, ALUOperation::Orr, 0b1111_1111);
        assert_eq!(result, 0b1111_1111);
    }

    #[test]
    fn alu_xor_returns_bitwise_xor_of_two_values() {
        let alu = ALU::new();
        let result = alu.execute(0b1100_1010, ALUOperation::Xor, 0b1010_1100);
        assert_eq!(result, 0b0110_0110);
    }

    #[test]
    fn alu_xor_with_zero_returns_other_operand() {
        let alu = ALU::new();
        let result = alu.execute(0b1010_0101, ALUOperation::Xor, 0b0000_0000);
        assert_eq!(result, 0b1010_0101);
    }

    #[test]
    fn alu_xor_of_identical_values_returns_zero() {
        let alu = ALU::new();
        let result = alu.execute(0b1010_0101, ALUOperation::Xor, 0b1010_0101);
        assert_eq!(result, 0);
    }

    #[test]
    fn alu_not_inverts_all_bits() {
        let alu = ALU::new();
        assert_eq!(alu.execute(0b1010_0101, ALUOperation::Not, 0), 0b0101_1010);
    }

    #[test]
    fn alu_not_of_zero_returns_all_bits_set() {
        let alu = ALU::new();
        assert_eq!(alu.execute(0b0000_0000, ALUOperation::Not, 0), 0b1111_1111);
    }

    #[test]
    fn alu_not_of_all_bits_set_returns_zero() {
        let alu = ALU::new();
        assert_eq!(alu.execute(0b1111_1111, ALUOperation::Not, 0), 0b0000_0000);
    }

    #[test]
    fn alu_bitwise_operations_exhaustive() {
        let alu = ALU::new();

        // Test every possible combination of two 8-bit operands.
        for a in 0..=u8::MAX {
            for b in 0..=u8::MAX {
                // AND
                assert_eq!(
                    alu.execute(a, ALUOperation::And, b),
                    a & b,
                    "AND failed: a={a:#010b}, b={b:#010b}"
                );

                // OR
                assert_eq!(
                    alu.execute(a, ALUOperation::Orr, b),
                    a | b,
                    "OR failed: a={a:#010b}, b={b:#010b}"
                );

                // XOR
                assert_eq!(
                    alu.execute(a, ALUOperation::Xor, b),
                    a ^ b,
                    "XOR failed: a={a:#010b}, b={b:#010b}"
                );

                // NOT (only operand a is relevant)
                assert_eq!(
                    alu.execute(a, ALUOperation::Not, 0),
                    !a,
                    "NOT failed: a={a:#010b}"
                );
            }
        }
    }
}
