// SPDX-License-Identifier: MIT
pragma solidity *;

// An argument is a call yielding no value, which also lacks its own argument.
contract C {
    function f() public pure {
        assembly {
            function g(a) {}
            pop(g())
        }
    }
}
