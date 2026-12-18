// SPDX-License-Identifier: MIT
pragma solidity *;

// An argument is a call yielding two values.
contract C {
    function f() public pure {
        assembly {
            function g() -> a, b {}
            pop(g())
        }
    }
}
