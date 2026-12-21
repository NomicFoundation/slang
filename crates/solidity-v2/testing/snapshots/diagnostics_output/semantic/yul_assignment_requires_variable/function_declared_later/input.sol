// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function is assigned to above its definition.
contract C {
    function f() public pure {
        assembly {
            g := 1
            function g() {}
        }
    }
}
