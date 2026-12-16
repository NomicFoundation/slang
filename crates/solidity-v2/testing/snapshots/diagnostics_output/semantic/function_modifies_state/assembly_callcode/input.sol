// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function uses `callcode` in inline assembly.
contract C {
    function f() public view {
        assembly {
            pop(callcode(0, 0, 0, 0, 0, 0, 0))
        }
    }
}
