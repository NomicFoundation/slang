// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m(uint256 a) {
        _;
    }
}

contract B is A {
    modifier m(uint8 a) {
        _;
    }
}
