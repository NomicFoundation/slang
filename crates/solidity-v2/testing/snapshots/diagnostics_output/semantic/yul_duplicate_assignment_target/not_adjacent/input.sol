// SPDX-License-Identifier: MIT
pragma solidity *;

// An assignment targets `a` twice, with another variable between them.
contract C {
    function f() public pure {
        assembly {
            function triple() -> x, y, z {}
            let a, b
            a, b, a := triple()
        }
    }
}
