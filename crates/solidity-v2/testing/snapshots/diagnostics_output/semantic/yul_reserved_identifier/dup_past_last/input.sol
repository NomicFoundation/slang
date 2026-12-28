// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name `dup17`, which is no instruction.
contract C {
    function f() public pure {
        assembly {
            let dup17 := 0
        }
    }
}
