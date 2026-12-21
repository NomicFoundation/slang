// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function is used as a value.
contract C {
    function f() public pure {
        assembly {
            function g() -> v {}
            let x := g
        }
    }
}
