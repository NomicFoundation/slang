// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in is used as a value.
contract C {
    function f() public pure {
        assembly {
            let x := mload
        }
    }
}
