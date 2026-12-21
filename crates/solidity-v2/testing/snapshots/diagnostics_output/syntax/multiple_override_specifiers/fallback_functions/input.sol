// SPDX-License-Identifier: MIT
pragma solidity *;

contract B {
    fallback() external virtual {}
}

contract C is B {
    fallback() external override override {}
}
