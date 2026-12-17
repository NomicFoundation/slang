// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function invokes a modifier that modifies the state.
contract Base {
    uint256 x;

    modifier writes() {
        x = 1;
        _;
    }
}

contract C is Base {
    function f() public view writes {}
}
