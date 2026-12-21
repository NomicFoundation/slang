// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function takes the name of the `jumpdest` instruction.
contract C {
    function f() public pure {
        assembly {
            function jumpdest() {}
        }
    }
}
