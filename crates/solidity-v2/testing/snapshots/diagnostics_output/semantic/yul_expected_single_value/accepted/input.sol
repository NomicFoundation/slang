// SPDX-License-Identifier: MIT
pragma solidity *;

// An argument is a call yielding one value.
contract C {
    function f() public pure {
        assembly {
            function g() -> v {}
            pop(g())
        }
    }
}
