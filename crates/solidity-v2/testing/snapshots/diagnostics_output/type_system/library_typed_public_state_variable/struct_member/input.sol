// SPDX-License-Identifier: MIT
pragma solidity *;

library L {}

contract C {
    struct S {
        L l;
        uint256 a;
    }

    S public s;
}
