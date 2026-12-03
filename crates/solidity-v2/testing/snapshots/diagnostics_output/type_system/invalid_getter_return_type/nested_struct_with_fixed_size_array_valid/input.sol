// SPDX-License-Identifier: MIT
pragma solidity *;

// A nested struct is returned whole, fixed-size arrays included.
contract C {
    struct T {
        uint256[2] values;
        uint256 a;
    }

    struct S {
        T t;
        uint256 b;
    }

    S public s;
}
