// SPDX-License-Identifier: MIT
pragma solidity *;

// An immutable is known at compile time only when its value is a number literal.
contract C {
    uint256 immutable assignedInConstructor;
    uint256 immutable fromEnvironment = block.timestamp;
    bool immutable booleanLiteral = true;
    uint256 immutable converted = uint256(1);

    constructor() {
        assignedInConstructor = 1;
    }

    function f() public pure returns (uint256, uint256, bool, uint256) {
        return (assignedInConstructor, fromEnvironment, booleanLiteral, converted);
    }
}
