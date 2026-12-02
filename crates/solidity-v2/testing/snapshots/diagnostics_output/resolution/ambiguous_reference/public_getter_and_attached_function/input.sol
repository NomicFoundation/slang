// SPDX-License-Identifier: MIT
pragma solidity *;

library L {
    function total(C) internal pure returns (uint256) {
        return 1;
    }
}

contract C {
    uint256 public total;
}

contract D {
    using L for C;

    // Both the getter and the library function accept a call without
    // arguments.
    function test(C c) public view {
        c.total();
    }
}
