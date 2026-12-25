// SPDX-License-Identifier: MIT
pragma solidity *;

contract Base {
    modifier m() {
        _;
    }
}

contract A is Base {}

contract B is Base {}

contract C is A, B {}
