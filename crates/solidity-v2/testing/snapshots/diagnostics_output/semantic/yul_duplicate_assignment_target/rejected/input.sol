// SPDX-License-Identifier: MIT
pragma solidity *;

// An assignment targets `a` twice.
contract C {
    function f() public pure {
        assembly {
            function pair() -> x, y {}
            let a, b
            a, a := pair()
        }
    }
}
