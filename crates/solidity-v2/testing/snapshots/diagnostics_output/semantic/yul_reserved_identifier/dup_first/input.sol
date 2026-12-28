// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of `dup1`, the first dup instruction.
contract C {
    function f() public pure {
        assembly {
            let dup1 := 0
        }
    }
}
