// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m() {
        _;
    }
}

contract B is A {
    modifier m() {
        _;
    }
}

contract C is A, B {}
