// SPDX-License-Identifier: MIT
pragma solidity *;

// A `let` initializer reads the variable it declares.
contract C {
    function f() public pure {
        assembly {
            let x := x
        }
    }
}
