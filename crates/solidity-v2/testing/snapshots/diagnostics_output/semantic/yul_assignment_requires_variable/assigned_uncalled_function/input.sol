// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function is assigned to, and its value is a Yul function named without a call.
contract C {
    function f() public pure {
        assembly {
            function g() {}
            g := g
        }
    }
}
