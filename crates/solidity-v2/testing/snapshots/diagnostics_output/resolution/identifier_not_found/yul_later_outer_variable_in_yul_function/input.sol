// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function reads a variable that the block around it declares later.
contract C {
    function f() public pure {
        assembly {
            function g() -> r {
                r := x
            }
            pop(g())
            let x := 1
        }
    }
}
