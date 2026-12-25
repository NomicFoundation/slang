// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() external pure virtual returns (uint256) {
        return 1;
    }
}

contract B is A {
    uint256 internal immutable override f = 1;
}
