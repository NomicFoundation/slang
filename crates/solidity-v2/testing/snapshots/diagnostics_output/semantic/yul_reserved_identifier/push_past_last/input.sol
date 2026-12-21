// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name `push33`, which is no instruction.
contract C {
    function f() public pure {
        assembly {
            let push33 := 0
        }
    }
}
