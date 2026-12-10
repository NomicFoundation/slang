// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function reads a variable of the block around it.
contract C {
    function f() public pure {
        assembly {
            let x := 1
            function g() -> r {
                r := x
            }
            pop(g())
        }
    }
}
