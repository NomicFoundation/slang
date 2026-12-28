use slang_solidity_v2_common::diagnostics::kinds::semantic::YulStringLiteralTooLong;
use slang_solidity_v2_common::diagnostics::kinds::type_system::LiteralTooLarge;
use slang_solidity_v2_common::utils::strings::strip_string_literal_prefix_and_quotes;
use slang_solidity_v2_ir::ir;

use super::Pass;
use crate::types::literals::{value_of_string_literals, yul_literal_value};

/// The most bytes a string literal holds: one word.
const MAX_STRING_LENGTH: usize = 32;

impl Pass<'_> {
    /// Checks Yul literals.
    ///
    /// Reports number literals (decimal or hex) whose value does not fit
    /// into 256 bits, and string literals longer than 32 bytes.
    pub(super) fn check_yul_literal(&mut self, node: &ir::YulLiteral) {
        match node {
            ir::YulLiteral::DecimalLiteral(_) | ir::YulLiteral::HexLiteral(_) => {
                if yul_literal_value(node).is_none() {
                    self.push_diagnostic(node, LiteralTooLarge);
                }
            }
            // Decoding never makes a literal longer than its source text, so a
            // short one needs no decoding.
            ir::YulLiteral::StringLiteral(literal) if literal.text.len() > MAX_STRING_LENGTH => {
                let length = value_of_string_literals(std::slice::from_ref(literal)).len();
                self.check_yul_string_length(node, length);
            }
            ir::YulLiteral::StringLiteral(_) => {}
            ir::YulLiteral::HexStringLiteral(literal) => {
                // Every byte is two hex digits, with optional `_` separators
                // between them.
                let length = strip_string_literal_prefix_and_quotes(&literal.text, "hex")
                    .bytes()
                    .filter(|byte| *byte != b'_')
                    .count()
                    / 2;
                self.check_yul_string_length(node, length);
            }
            ir::YulLiteral::TrueKeyword(_) | ir::YulLiteral::FalseKeyword(_) => {}
        }
    }

    /// Reports a string literal `node` of `length` decoded bytes that does not
    /// fit in a word.
    fn check_yul_string_length(&mut self, node: &ir::YulLiteral, length: usize) {
        if length > MAX_STRING_LENGTH {
            self.push_diagnostic(node, YulStringLiteralTooLong { length });
        }
    }
}
