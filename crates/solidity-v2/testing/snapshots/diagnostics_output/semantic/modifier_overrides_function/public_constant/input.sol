// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    uint256 public constant m = 1;
}

contract B is A {
    modifier m() {
        _;
    }
}
