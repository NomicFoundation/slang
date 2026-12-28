// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of `difficulty`, which stays reserved after Paris retires it.
contract C {
    function f() public pure {
        assembly {
            let difficulty := 0
        }
    }
}
