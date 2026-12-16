// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function uses `create2`, which exists from Constantinople.
contract C {
    function f() public view {
        assembly {
            pop(create2(0, 0, 0, 0))
        }
    }
}
