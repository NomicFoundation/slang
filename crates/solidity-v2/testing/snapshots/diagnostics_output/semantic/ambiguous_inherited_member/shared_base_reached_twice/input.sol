// SPDX-License-Identifier: MIT
pragma solidity *;

contract Base {
    function f() public virtual {}
}

contract A is Base {}

contract B is Base {}

contract C is A, B {}
