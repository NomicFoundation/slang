// SPDX-License-Identifier: MIT
pragma solidity *;

fixed constant X = 1;

// Inline assembly assigns to a fixed-point constant: the constant is the
// error, not its type.
contract C {
    function f() public pure {
        assembly {
            X := 2
        }
    }
}
