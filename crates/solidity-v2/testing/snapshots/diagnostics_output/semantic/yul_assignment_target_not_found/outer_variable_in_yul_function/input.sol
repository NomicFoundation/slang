// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function assigns to a variable of the block around it.
contract C {
    function f() public pure {
        assembly {
            let x := 1
            function g() {
                x := 2
            }
            g()
        }
    }
}
