// SPDX-License-Identifier: MIT
pragma solidity *;

// `-2**255 - 0.5` is below the smallest signed value, though its integer part
// is not, so it cannot be an item of an array literal.

function f() pure {
    [-2**255 - 0.5];
}
