// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of `push32`, the last push instruction.
contract C {
    function f() public pure {
        assembly {
            let push32 := 0
        }
    }
}
