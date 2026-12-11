// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of `push0`, reserved from 0.8.20.
contract C {
    function f() public pure {
        assembly {
            let push0 := 0
        }
    }
}
