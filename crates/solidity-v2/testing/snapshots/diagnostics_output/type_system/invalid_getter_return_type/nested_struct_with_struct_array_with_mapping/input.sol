// SPDX-License-Identifier: MIT
pragma solidity *;

// A nested struct is returned whole, so the structs in its array cannot hold a mapping.
contract C {
    struct U {
        mapping(uint256 => uint256) m;
    }

    struct T {
        U[] us;
        uint256 a;
    }

    struct S {
        T t;
        uint256 b;
    }

    S public s;
}
