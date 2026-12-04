// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of `dup16`, the last dup instruction.
contract C {
    function f() public pure {
        assembly {
            let dup16 := 0
        }
    }
}
