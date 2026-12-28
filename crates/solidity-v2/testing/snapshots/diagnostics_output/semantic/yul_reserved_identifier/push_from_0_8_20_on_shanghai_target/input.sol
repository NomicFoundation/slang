// SPDX-License-Identifier: MIT
pragma solidity *;

// `push0` is reserved on Shanghai, the target that introduces the instruction.
contract C {
    function f() public pure {
        assembly {
            let push0 := 0
        }
    }
}
