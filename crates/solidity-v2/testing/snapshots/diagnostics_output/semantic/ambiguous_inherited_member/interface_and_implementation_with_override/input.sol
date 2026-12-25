// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

contract A is I {
    function f() public virtual override {}
}

interface J is I {}

contract C is J, A {}
