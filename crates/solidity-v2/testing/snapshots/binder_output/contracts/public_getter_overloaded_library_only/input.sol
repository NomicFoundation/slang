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

    // Only the library function accepts a call without arguments.
    function test(C c) public pure returns (bool) {
        return c.balances();
    }
}
