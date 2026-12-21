// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m() virtual {
        _;
    }
}

contract B {
    modifier m() virtual {
        _;
    }
}

contract C is A, B {
    // Overrides 'A.m' and 'B.m' without listing them.
    modifier m() override {
        _;
    }
}
