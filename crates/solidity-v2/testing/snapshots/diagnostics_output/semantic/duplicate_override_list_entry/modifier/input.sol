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
    // Lists 'B' twice.
    modifier m() override(A, B, B) {
        _;
    }
}
