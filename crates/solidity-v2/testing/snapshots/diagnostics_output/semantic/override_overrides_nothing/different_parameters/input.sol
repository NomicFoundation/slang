// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f(uint256) public virtual {}
}

contract C is A {
    // 'f()' and 'f(uint256)' are different functions.
    function f() public override {}
}
