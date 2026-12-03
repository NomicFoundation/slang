// SPDX-License-Identifier: MIT
pragma solidity *;

// A nested struct is returned whole, so its array of internal functions cannot be omitted.
contract C {
    struct T {
        function() internal[] fs;
        uint256 a;
    }

    struct S {
        T t;
        uint256 b;
    }

    S public s;
}
