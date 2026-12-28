// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function parameter is called.
contract C {
    function f() public pure {
        assembly {
            function g(p) {
                p()
            }
        }
    }
}
