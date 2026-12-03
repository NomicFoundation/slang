// SPDX-License-Identifier: MIT
pragma solidity *;

// Two variables are declared from a call yielding two values.
contract C {
    function f() public pure {
        assembly {
            function pair() -> x, y {}
            let a, b := pair()
        }
    }
}
