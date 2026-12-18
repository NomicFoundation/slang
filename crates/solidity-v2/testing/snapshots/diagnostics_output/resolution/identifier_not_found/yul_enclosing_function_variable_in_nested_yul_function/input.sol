// SPDX-License-Identifier: MIT
pragma solidity *;

// A nested Yul function reads a variable of the function around it.
contract C {
    function f() public pure {
        assembly {
            function g() -> r {
                let a := 1
                function h() -> s {
                    s := a
                }
                r := h()
            }
            pop(g())
        }
    }
}
