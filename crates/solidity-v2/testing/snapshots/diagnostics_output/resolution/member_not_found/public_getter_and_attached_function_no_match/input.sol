// SPDX-License-Identifier: MIT
pragma solidity *;

library L {
    function balances(C) internal pure returns (bool) {
        return true;
    }
}

contract C {
    mapping(address => uint256) public balances;
}

contract D {
    using L for C;

    // Neither the getter nor the library function accepts two arguments.
    function test(C c) public view {
        c.balances(1, 2);
    }
}
