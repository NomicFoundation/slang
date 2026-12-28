// SPDX-License-Identifier: MIT
pragma solidity *;

// Two variables are assigned a call yielding one value, given the wrong number of arguments.
contract C {
    function f() public pure {
        assembly {
            function g() -> v {}
            let a, b
            a, b := g(1)
        }
    }
}
