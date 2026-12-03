// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in is assigned to.
contract C {
    function f() public pure {
        assembly {
            mload := 1
        }
    }
}
