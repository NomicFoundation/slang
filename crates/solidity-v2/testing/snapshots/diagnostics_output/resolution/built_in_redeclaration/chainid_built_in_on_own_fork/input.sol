// SPDX-License-Identifier: MIT
pragma solidity *;

// On Istanbul, `chainid` is a Yul built-in, so its declaration is a built-in
// redeclaration.
contract C {
    function f() public pure {
        assembly {
            let chainid := 1
        }
    }
}
