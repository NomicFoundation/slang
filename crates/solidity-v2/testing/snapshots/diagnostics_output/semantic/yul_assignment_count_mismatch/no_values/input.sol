// SPDX-License-Identifier: MIT
pragma solidity *;

// A variable is assigned a call yielding no values.
contract C {
    function f() public pure {
        assembly {
            function g() {}
            let a
            a := g()
        }
    }
}
