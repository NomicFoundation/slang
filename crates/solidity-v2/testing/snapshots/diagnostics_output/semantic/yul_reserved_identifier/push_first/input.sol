// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of `push1`, the first push instruction
// reserved on every version.
contract C {
    function f() public pure {
        assembly {
            let push1 := 0
        }
    }
}
