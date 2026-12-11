// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of `jumpdest`, which inline assembly does not allow.
contract C {
    function f() public pure {
        assembly {
            let jumpdest := 0
        }
    }
}
