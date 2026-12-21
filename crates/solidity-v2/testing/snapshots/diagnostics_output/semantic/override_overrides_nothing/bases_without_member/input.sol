// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function g() public {}
}

contract C is A {
    function f() public override {}
}
