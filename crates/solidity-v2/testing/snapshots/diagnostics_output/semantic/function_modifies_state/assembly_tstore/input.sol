// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function uses `tstore`, which exists from 0.8.24.
contract C {
    function f() public view {
        assembly {
            tstore(0, 0)
        }
    }
}
