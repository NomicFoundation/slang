// SPDX-License-Identifier: MIT
pragma solidity *;

// An assignment targets `a` twice and is given a single value.
contract C {
    function f() public pure {
        assembly {
            let a
            a, a := 1
        }
    }
}
