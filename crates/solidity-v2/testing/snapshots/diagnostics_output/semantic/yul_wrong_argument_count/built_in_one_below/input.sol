// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in taking two arguments is called with one.
contract C {
    function f() public pure {
        assembly {
            mstore(0)
        }
    }
}
