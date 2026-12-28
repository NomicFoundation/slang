// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable is called with a Yul function named without a call as its argument.
contract C {
    function f() public pure {
        assembly {
            function g() -> v {}
            let x := 1
            x(g)
        }
    }
}
