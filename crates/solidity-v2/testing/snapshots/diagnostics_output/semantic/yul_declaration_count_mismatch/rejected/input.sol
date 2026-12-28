// SPDX-License-Identifier: MIT
pragma solidity *;

// One variable is declared from a call yielding two values.
contract C {
    function f() public pure {
        assembly {
            function pair() -> x, y {}
            let a := pair()
        }
    }
}
