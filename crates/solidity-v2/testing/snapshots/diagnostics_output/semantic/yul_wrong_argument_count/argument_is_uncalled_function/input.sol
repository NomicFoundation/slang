// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function taking two arguments is called with one, a Yul function named without a call.
contract C {
    function f() public pure {
        assembly {
            function h() -> v {}
            function g(a, b) {}
            g(h)
        }
    }
}
