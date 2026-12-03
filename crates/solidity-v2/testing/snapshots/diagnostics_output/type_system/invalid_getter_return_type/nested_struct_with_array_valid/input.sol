// SPDX-License-Identifier: MIT
pragma solidity *;

// A nested struct is returned whole, arrays included.
contract C {
    struct T {
        uint256[] values;
        uint256 a;
    }

    struct S {
        T t;
        uint256 b;
    }

    S public s;
}
