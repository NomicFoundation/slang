// SPDX-License-Identifier: MIT
pragma solidity *;

// An expression statement calls a Yul function yielding a value.
contract C {
    function f() public pure {
        assembly {
            function g() -> v {}
            g()
        }
    }
}
