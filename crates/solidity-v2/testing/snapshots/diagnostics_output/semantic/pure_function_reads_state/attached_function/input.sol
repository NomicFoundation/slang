// SPDX-License-Identifier: MIT
pragma solidity *;

// Naming a function attached to a storage struct reads the struct, and naming
// one attached to a storage array does not.
library L {
    function ofStruct(C.S storage) internal pure {}

    function ofArray(uint256[] storage) internal pure {}
}

contract C {
    using L for S;
    using L for uint256[];

    struct S {
        uint256 member;
    }

    function callOnStruct(S storage s) internal pure {
        s.ofStruct();
    }

    function callOnArray(uint256[] storage items) internal pure {
        items.ofArray();
    }
}
