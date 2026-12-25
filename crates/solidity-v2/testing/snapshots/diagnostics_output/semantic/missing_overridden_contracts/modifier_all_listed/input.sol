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
    modifier m() override(A, B) {
        _;
    }
}
