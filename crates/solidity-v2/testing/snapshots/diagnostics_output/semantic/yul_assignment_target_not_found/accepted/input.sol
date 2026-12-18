// SPDX-License-Identifier: MIT
pragma solidity *;

// The assigned name is a declared Yul variable.
contract C {
    function f() public pure {
        assembly {
            let y := 0
            y := 1
        }
    }
}
