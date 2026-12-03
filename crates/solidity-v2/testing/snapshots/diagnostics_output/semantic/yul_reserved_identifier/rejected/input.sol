// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of the `swap1` instruction.
contract C {
    function f() public pure {
        assembly {
            let swap1 := 0
        }
    }
}
