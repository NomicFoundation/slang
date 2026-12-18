// SPDX-License-Identifier: MIT
pragma solidity *;

// One variable is assigned the two values of a call.
contract C {
    function f() public pure {
        assembly {
            function pair() -> x, y {}
            let a
            a := pair()
        }
    }
}
