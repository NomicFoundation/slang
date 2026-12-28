// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in is assigned to a Yul variable.
contract C {
    function f() public pure {
        assembly {
            let x := 0
            x := mload
        }
    }
}
