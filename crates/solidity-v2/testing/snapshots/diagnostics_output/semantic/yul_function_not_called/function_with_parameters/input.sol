// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function taking arguments is used as a value.
contract C {
    function f() public pure {
        assembly {
            function g(a, b) -> v {}
            let x := g
        }
    }
}
