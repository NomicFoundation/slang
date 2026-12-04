// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f() external {}

    function f(uint256) external {}

    function g() external {}

    function ambiguous() external view returns (bytes4) {
        // The operand of the member access is an overload set, which no call
        // arguments narrow down.
        return this.f.selector;
    }

    function unambiguous() external view returns (bytes4) {
        return this.g.selector;
    }
}
