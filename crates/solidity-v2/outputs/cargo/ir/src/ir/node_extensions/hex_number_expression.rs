use crate::ir;

impl ir::HexNumberExpressionStruct {
    /// The number of hex digits, without the `0x` prefix and `_` separators.
    pub fn digit_count(&self) -> usize {
        self.literal.unparse().chars().filter(|c| *c != '_').count() - 2
    }

    /// Whether this is an address literal, which has 40 hex digits.
    pub fn is_address(&self) -> bool {
        self.digit_count() == 40
    }
}
