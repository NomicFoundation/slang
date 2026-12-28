// SPDX-License-Identifier: MIT
pragma solidity *;

// The assigned name is declared nowhere.
contract C {
    function f() public pure {
        assembly {
            y := 1
        }
    }
}
