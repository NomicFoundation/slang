// SPDX-License-Identifier: MIT
pragma solidity *;

// A nested Yul function reads a parameter of the function around it.
contract C {
    function f() public pure {
        assembly {
            function g(a) -> r {
                function h() -> s {
                    s := a
                }
                r := h()
            }
            pop(g(1))
        }
    }
}
