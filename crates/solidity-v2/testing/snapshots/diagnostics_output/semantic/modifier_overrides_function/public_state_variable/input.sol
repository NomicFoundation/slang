// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    uint256 public m;
}

contract B is A {
    modifier m() {
        _;
    }
}
