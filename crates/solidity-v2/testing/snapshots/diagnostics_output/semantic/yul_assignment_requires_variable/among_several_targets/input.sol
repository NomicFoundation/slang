// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function is one of several assignment targets.
contract C {
    function f() public pure {
        assembly {
            function pair() -> x, y {}
            function g() {}
            let a
            a, g := pair()
        }
    }
}
