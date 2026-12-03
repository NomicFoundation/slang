// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function parameter takes the name of the `jumpdest` instruction.
contract C {
    function f() public pure {
        assembly {
            function g(jumpdest) {}
        }
    }
}
