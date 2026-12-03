// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable is read after its `let`.
contract C {
    function f() public pure {
        assembly {
            let b := 1
            let a := b
        }
    }
}
