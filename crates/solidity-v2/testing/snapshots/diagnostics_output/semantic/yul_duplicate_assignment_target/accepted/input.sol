// SPDX-License-Identifier: MIT
pragma solidity *;

// An assignment targets two different variables.
contract C {
    function f() public pure {
        assembly {
            function pair() -> x, y {}
            let a, b
            a, b := pair()
        }
    }
}
