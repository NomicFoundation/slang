// SPDX-License-Identifier: MIT
pragma solidity *;

// The nearest accepted input. An assignment to one variable has the value that
// was assigned.

contract C {
    function f() public pure returns (uint256, uint256) {
        uint256 x;
        return (x = 1, 2);
    }

    function g() public pure returns (uint256[1] memory) {
        uint256 x;
        return [x = 1];
    }
}
