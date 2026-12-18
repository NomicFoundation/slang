// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function taking no arguments is called with one.
contract C {
    function f() public pure {
        assembly {
            function g() {}
            g(1)
        }
    }
}
