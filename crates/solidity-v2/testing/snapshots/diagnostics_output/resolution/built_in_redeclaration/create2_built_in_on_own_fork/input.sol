// SPDX-License-Identifier: MIT
pragma solidity *;

// On Constantinople, `create2` is a Yul built-in, so its declaration is a
// built-in redeclaration.
contract C {
    function f() public pure {
        assembly {
            let create2 := 1
        }
    }
}
