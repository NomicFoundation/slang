// SPDX-License-Identifier: MIT
pragma solidity *;

// An array member is omitted, so the structs in it may hold a mapping.
contract C {
    struct T {
        mapping(uint256 => uint256) m;
    }

    struct S {
        T[] ts;
        uint256 a;
    }

    S public s;
}
