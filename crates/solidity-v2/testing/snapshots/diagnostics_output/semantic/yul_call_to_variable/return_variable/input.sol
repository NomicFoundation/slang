// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function return variable is called.
contract C {
    function f() public pure {
        assembly {
            function g() -> r {
                r()
            }
        }
    }
}
