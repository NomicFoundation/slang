// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m() {
        _;
    }
}

contract B is A {
    // Neither modifier has a specifier, so the syntax is valid in every
    // version. `A.m` is not `virtual`, and `B.m` is not marked `override`.
    modifier m() {
        _;
    }
}
