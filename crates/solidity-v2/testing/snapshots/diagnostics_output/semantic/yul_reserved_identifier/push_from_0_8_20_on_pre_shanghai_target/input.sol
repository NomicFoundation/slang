// SPDX-License-Identifier: MIT
pragma solidity *;

// `push0` is reserved from 0.8.20 whatever the EVM target, also on one
// before Shanghai, where the instruction does not exist.
contract C {
    function f() public pure {
        assembly {
            let push0 := 0
        }
    }
}
