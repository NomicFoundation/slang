// SPDX-License-Identifier: MIT
pragma solidity *;

// An expression statement yields two values.
contract C {
    function f() public pure {
        assembly {
            function pair() -> x, y {}
            pair()
        }
    }
}
