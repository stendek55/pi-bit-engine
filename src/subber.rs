use crate::BitByte;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitSubtractor8Result {
    pub difference: BitByte,
    pub borrow: bool,
}

pub struct BitSubtractor8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubberResult {
    pub difference: bool,
    pub borrow: bool,
}

// --------------------------------------------------
// 1-Bit Full Subtractor
// --------------------------------------------------

pub fn full_subber(a_bit: bool, b_bit: bool, borrow_in: bool) -> SubberResult {
    let a_bit = BitByte::new(u8::from(a_bit));
    let b_bit = BitByte::new(u8::from(!b_bit));
    let borrow_bit = BitByte::new(u8::from(!borrow_in));

    // Calculate partial sum using XOR
    let partial_sum = a_bit.bitwise_xor(b_bit);

    // Calculate difference using XOR and carry-in
    let difference = partial_sum.bitwise_xor(borrow_bit);

    // Calculate carry using AND and OR
    let carry = a_bit
        .bitwise_and(b_bit)
        .bitwise_or(partial_sum.bitwise_and(borrow_bit));

    SubberResult {
        difference: difference.check_bit(0).expect("bit 0 must be valid"),
        borrow: !carry.check_bit(0).expect("bit 0 must be valid"),
    }
}

// --------------------------------------------------
// 8-Bit Subtractor mit Borrow Chain
// --------------------------------------------------

impl BitSubtractor8 {
    pub fn subtract(a: u8, b: u8) -> BitSubtractor8Result {
        let a_byte = BitByte::new(a);
        let b_byte = BitByte::new(b);

        let mut difference = BitByte::new(0);
        let mut borrow = false;

        // Vom niederwertigsten zum höchstwertigen Bit
        for index in 0..8 {
            let a_bit = a_byte.check_bit(index).expect("index muss valide sein!");
            let b_bit = b_byte.check_bit(index).expect("index muss valide sein!");

            // 1-Bit Subtraktion
            let result = full_subber(a_bit, b_bit, borrow);

            // Ergebnisbit in das Ergebnisbyte übernehmen
            if result.difference {
                difference = difference.set_bit(index).expect("index muss valide sein!");
            }

            // Borrow an die nächste Bitposition weiterreichen
            borrow = result.borrow;
        }

        BitSubtractor8Result { difference, borrow }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtract_simple_values_without_borrow() {
        // 10 - 3 = 7
        // Das Ergebnis passt in ein Byte und benötigt
        // keinen finalen Borrow.
        let result = BitSubtractor8::subtract(10, 3);

        assert_eq!(result.difference.value(), 7);
        assert!(!result.borrow);
    }

    #[test]
    fn subtract_equal_values_returns_zero() {
        // Jede Zahl minus sich selbst ergibt 0.
        // Es darf kein Borrow übrig bleiben.
        let result = BitSubtractor8::subtract(42, 42);

        assert_eq!(result.difference.value(), 0);
        assert!(!result.borrow);
    }

    #[test]
    fn subtract_requires_internal_borrow() {
        // 8 - 1 = 7
        //
        // Binär:
        // 00001000
        // 00000001
        //
        // Die unteren Bits benötigen ein Borrow,
        // das durch die Bitpositionen weitergegeben wird.
        let result = BitSubtractor8::subtract(8, 1);

        assert_eq!(result.difference.value(), 7);
        assert!(!result.borrow);
    }

    #[test]
    fn subtract_underflow_returns_final_borrow() {
        // 3 - 5 ist mathematisch -2.
        //
        // Im 8-Bit-unsigned-System:
        // 3 - 5 = 254 (Wraparound)
        //
        // Der finale Borrow muss anzeigen,
        // dass das mathematische Ergebnis negativ war.
        let result = BitSubtractor8::subtract(3, 5);

        assert_eq!(result.difference.value(), 254);
        assert!(result.borrow);
    }

    #[test]
    fn subtract_zero_from_zero() {
        // Sonderfall am unteren Rand.
        let result = BitSubtractor8::subtract(0, 0);

        assert_eq!(result.difference.value(), 0);
        assert!(!result.borrow);
    }

    #[test]
    fn subtract_exhaustive_all_8bit_values() {
        // Alle 256 × 256 möglichen Kombinationen testen.
        for a in 0u8..=255 {
            for b in 0u8..=255 {
                let result = BitSubtractor8::subtract(a, b);

                // Referenzberechnung außerhalb unserer Bit-Engine
                let expected_difference = a.wrapping_sub(b);
                let expected_borrow = a < b;

                assert_eq!(
                    result.difference.value(),
                    expected_difference,
                    "Difference falsch bei a={a}, b={b}"
                );

                assert_eq!(
                    result.borrow, expected_borrow,
                    "Borrow falsch bei a={a}, b={b}"
                );
            }
        }
    }

    #[test]
    fn full_subber_exhaustive() {
        for a in [false, true] {
            for b in [false, true] {
                for borrow_in in [false, true] {
                    let result = full_subber(a, b, borrow_in);

                    let reference = a as i8 - b as i8 - borrow_in as i8;

                    assert_eq!(result.difference, reference & 1 == 1);
                    assert_eq!(result.borrow, reference < 0);
                }
            }
        }
    }
}
