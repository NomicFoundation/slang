// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in is passed as an argument.
contract C {
    function f() public pure {
        assembly {
            pop(mload)
        }
    }
}
