// SPDX-License-Identifier: MIT
pragma solidity *;

// A nested struct is returned whole, so its fixed-size array of internal functions cannot be omitted.
contract C {
    struct T {
        function() internal[2] fs;
        uint256 a;
    }

    struct S {
        T t;
        uint256 b;
    }

    S public s;
}
