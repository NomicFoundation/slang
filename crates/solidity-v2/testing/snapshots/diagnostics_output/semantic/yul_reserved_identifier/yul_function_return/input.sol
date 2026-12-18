// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function return variable takes the name of the `jumpdest` instruction.
contract C {
    function f() public pure {
        assembly {
            function g() -> jumpdest {}
        }
    }
}
