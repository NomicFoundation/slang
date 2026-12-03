// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function is assigned to a Yul variable.
contract C {
    function f() public pure {
        assembly {
            function g() -> v {}
            let x := 0
            x := g
        }
    }
}
