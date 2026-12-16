// SPDX-License-Identifier: MIT
pragma solidity *;

// A function is checked against the most derived modifier of its contract, and
// not against the one that it overrides.
contract Base {
    uint256 x;

    modifier m() virtual {
        x = 1;
        _;
    }

    function ofBase() public view m {}
}

contract C is Base {
    modifier m() override {
        _;
    }

    function ofDerived() public pure m {}
}
