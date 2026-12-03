// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function is passed as an argument.
contract C {
    function f() public pure {
        assembly {
            function g() -> v {}
            pop(g)
        }
    }
}
