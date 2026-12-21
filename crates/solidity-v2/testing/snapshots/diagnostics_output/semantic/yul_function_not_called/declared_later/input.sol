// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function is used as a value above its definition.
contract C {
    function f() public pure {
        assembly {
            let x := g
            function g() -> v {}
        }
    }
}
