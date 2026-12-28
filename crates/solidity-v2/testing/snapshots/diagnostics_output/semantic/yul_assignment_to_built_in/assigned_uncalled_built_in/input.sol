// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in is assigned to, and its value is a built-in named without a call.
contract C {
    function f() public pure {
        assembly {
            mload := mload
        }
    }
}
