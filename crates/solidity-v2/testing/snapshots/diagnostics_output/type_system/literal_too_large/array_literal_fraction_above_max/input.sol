// SPDX-License-Identifier: MIT
pragma solidity *;

// `2**256 - 0.5` is above the largest unsigned value, though its integer part
// is not, so it cannot be an item of an array literal.

function f() pure {
    [2**256 - 0.5];
}
