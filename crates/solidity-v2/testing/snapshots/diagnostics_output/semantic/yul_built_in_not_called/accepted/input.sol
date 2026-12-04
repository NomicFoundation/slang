// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in is called.
contract C {
    function f() public pure {
        assembly {
            let x := mload(0)
        }
    }
}
