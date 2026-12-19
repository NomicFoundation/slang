// SPDX-License-Identifier: MIT
pragma solidity *;

// An event invocation has no value, so it cannot be a tuple component.

contract C {
    event Ev(uint256);

    function f() public {
        (Ev(1), 1);
        (Ev(1));
    }
}
