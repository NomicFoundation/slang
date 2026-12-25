// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m() {
        _;
    }
}

contract B {
    modifier m() {
        _;
    }
}

contract C {
    modifier m() {
        _;
    }
}

contract D is A, B, C {}
