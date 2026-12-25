// SPDX-License-Identifier: MIT
pragma solidity *;

function f() pure {}

function f(uint256) pure {}

contract B {
    function g() public virtual {}
}

contract C is B {
    // An overload set names no base contract to override from.
    function g() public override(f) {}
}
