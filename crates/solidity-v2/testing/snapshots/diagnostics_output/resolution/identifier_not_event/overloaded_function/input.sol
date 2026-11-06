// SPDX-License-Identifier: MIT
pragma solidity *;

// An `emit` names a set of overloaded functions.
contract C {
    function g() public {}
    function g(uint256) public {}

    function f() public {
        emit g(1);
    }
}
