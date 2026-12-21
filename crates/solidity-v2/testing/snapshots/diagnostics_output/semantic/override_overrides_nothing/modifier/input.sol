// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {}

contract C is A {
    modifier m() override {
        _;
    }
}
