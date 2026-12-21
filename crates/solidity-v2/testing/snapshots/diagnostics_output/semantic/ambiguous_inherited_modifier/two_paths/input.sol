// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m() {
        _;
    }
}

contract B is A {}

contract C {
    modifier m() {
        _;
    }
}

contract D is B, C {}
