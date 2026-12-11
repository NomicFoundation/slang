// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of `jumpdest`, and a later use of it is no
// further error.
contract C {
    function f() public pure {
        assembly {
            let jumpdest := 0
            pop(jumpdest)
        }
    }
}
