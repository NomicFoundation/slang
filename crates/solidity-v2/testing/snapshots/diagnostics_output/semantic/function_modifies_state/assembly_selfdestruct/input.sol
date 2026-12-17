// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function uses `selfdestruct` in inline assembly.
contract C {
    function f() public view {
        assembly {
            selfdestruct(0)
        }
    }
}
