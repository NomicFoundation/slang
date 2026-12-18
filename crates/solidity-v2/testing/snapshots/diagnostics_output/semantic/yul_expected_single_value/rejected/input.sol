// SPDX-License-Identifier: MIT
pragma solidity *;

// An argument is a call yielding no value.
contract C {
    function f() public pure {
        assembly {
            function g() {}
            pop(g())
        }
    }
}
