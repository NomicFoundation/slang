// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable is assigned the result of a built-in.
contract C {
    function f() public pure {
        assembly {
            let value := 0
            value := mload(0)
        }
    }
}
