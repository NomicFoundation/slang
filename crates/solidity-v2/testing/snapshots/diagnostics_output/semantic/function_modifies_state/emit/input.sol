// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function emits an event.
contract C {
    event E(uint256);

    function f() public view {
        emit E(1);
    }
}
