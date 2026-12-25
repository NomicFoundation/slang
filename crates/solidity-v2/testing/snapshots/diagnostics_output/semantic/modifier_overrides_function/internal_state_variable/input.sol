// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    // Not public, so it has no getter.
    uint256 internal m;
}

contract B is A {
    modifier m() {
        _;
    }
}
