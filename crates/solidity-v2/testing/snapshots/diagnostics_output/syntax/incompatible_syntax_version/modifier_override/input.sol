// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m() virtual {
        _;
    }
}

contract B is A {
    modifier m() override {
        _;
    }
}
