// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable is read before its `let`.
contract C {
    function f() public pure {
        assembly {
            let a := b
            let b := 1
        }
    }
}
