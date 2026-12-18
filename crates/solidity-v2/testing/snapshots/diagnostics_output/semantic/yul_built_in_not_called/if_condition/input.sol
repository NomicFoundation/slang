// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in is used as an `if` condition.
contract C {
    function f() public pure {
        assembly {
            if mload {}
        }
    }
}
