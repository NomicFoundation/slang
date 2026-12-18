// SPDX-License-Identifier: MIT
pragma solidity *;

// An expression statement calls a Yul function yielding no values.
contract C {
    function f() public pure {
        assembly {
            function g() {}
            g()
        }
    }
}
