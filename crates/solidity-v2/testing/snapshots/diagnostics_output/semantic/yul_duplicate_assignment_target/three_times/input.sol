// SPDX-License-Identifier: MIT
pragma solidity *;

// An assignment targets `a` three times.
contract C {
    function f() public pure {
        assembly {
            function triple() -> x, y, z {}
            let a
            a, a, a := triple()
        }
    }
}
