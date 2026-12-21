// SPDX-License-Identifier: MIT
pragma solidity *;

// An event invocation has no value, so it cannot be an array item.

contract C {
    event Ev(uint256);

    function f() public {
        [Ev(1)];
    }
}
