// SPDX-License-Identifier: MIT
pragma solidity *;

library L {}

contract C {
    struct T {
        L l;
        uint256 a;
    }

    struct S {
        T t;
        uint256 b;
    }

    S public s;
}
