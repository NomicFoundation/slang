// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function is assigned to.
contract C {
    function f() public pure {
        assembly {
            function g() {}
            g := 1
        }
    }
}
