// SPDX-License-Identifier: MIT
pragma solidity *;

// The nearest accepted input. `g` returns a value, which the array holds.

contract C {
    function g() internal pure returns (uint256) {
        return 1;
    }

    function f() public pure returns (uint256[1] memory) {
        return [g()];
    }
}
