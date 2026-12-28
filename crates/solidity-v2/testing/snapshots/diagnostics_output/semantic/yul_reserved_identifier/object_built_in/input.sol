// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of `datasize`, a built-in of Yul objects.
contract C {
    function f() public pure {
        assembly {
            let datasize := 0
        }
    }
}
