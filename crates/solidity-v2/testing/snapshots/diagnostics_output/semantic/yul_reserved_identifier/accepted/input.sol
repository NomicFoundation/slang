// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes a name that is no instruction.
contract C {
    function f() public pure {
        assembly {
            let swapped := 0
        }
    }
}
