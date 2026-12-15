// SPDX-License-Identifier: MIT
pragma solidity *;

// Every reference type is rejected in the transient location: strings,
// bytes, mappings, structs, and fixed-size arrays. Dynamic arrays are pinned
// by the sibling cases.
contract C {
    struct S {
        uint256 x;
    }

    string transient s;
    bytes transient b;
    mapping(uint256 => uint256) transient m;
    S transient st;
    uint256[3] transient f;
}
