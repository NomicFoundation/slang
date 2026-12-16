// SPDX-License-Identifier: MIT
pragma solidity *;

// The nearest accepted input. The struct holds no mapping.

contract C {
    struct S {
        uint256 a;
    }

    S s;

    function f() public view returns (uint256) {
        return [s][0].a;
    }
}
