// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m() virtual {
        _;
    }
}

contract B {}

contract C is A, B {
    // 'B' declares no 'm'.
    modifier m() override(A, B) {
        _;
    }
}
