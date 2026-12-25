// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    fallback() external virtual {}
}

contract B {
    fallback() external virtual {}
}

contract C is A, B {
    // Overrides both fallbacks without listing them.
    fallback() external override {}
}
