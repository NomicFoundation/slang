// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function taking one argument is called with one.
contract C {
    function f() public pure {
        assembly {
            function g(a) {}
            g(1)
        }
    }
}
