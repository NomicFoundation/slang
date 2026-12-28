// SPDX-License-Identifier: MIT
pragma solidity *;

// Three variables are declared from a call yielding two values.
contract C {
    function f() public pure {
        assembly {
            function pair() -> x, y {}
            let a, b, c := pair()
        }
    }
}
