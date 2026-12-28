// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function taking one argument is called with two.
contract C {
    function f() public pure {
        assembly {
            function g(a) {}
            g(1, 2)
        }
    }
}
