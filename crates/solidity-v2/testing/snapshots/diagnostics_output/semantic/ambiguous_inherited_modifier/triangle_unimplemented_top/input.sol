// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract A {
    // 'virtual' and 'override' on a modifier are rejected from 0.9.0.
    modifier m() virtual;
}

contract B is A {
    modifier m() virtual override {
        _;
    }
}

contract C is A, B {}
