// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() private {}
}

contract B {
    function f() private {}
}

contract C is A, B {}
