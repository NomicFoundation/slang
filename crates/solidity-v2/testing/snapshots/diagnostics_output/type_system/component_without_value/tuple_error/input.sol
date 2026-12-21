// SPDX-License-Identifier: MIT
pragma solidity *;

// Before 0.8.26 an error instance has no value, so it cannot be a tuple
// component.

contract C {
    error E(uint256);

    function f() public pure {
        (E(1), 1);
        (E(1));
    }
}
