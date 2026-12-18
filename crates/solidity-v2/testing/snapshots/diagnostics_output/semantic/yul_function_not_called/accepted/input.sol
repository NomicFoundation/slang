// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function is called.
contract C {
    function f() public pure {
        assembly {
            function g() -> v {}
            let x := g()
        }
    }
}
