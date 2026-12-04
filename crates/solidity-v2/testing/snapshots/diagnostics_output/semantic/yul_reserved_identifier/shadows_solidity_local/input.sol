// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of the `jumpdest` instruction, which also
// shadows a Solidity local variable.
contract C {
    function f() public pure {
        uint256 jumpdest;
        assembly {
            let jumpdest := 0
        }
    }
}
