// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable is passed to a built-in.
contract C {
    function f() public pure {
        assembly {
            let x := 1
            pop(x)
        }
    }
}
