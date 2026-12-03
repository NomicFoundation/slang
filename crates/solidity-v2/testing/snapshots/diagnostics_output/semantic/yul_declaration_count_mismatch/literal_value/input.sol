// SPDX-License-Identifier: MIT
pragma solidity *;

// Two variables are declared from a literal.
contract C {
    function f() public pure {
        assembly {
            let a, b := 1
        }
    }
}
