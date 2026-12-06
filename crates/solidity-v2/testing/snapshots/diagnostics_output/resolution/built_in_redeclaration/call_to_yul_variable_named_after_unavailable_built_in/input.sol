// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable may take the name of a built-in the target doesn't have, and
// a call by that name binds to the variable rather than to the built-in.
contract C {
    function f() public pure {
        assembly {
            let shl := 1
            shl(1, 2)
        }
    }
}
