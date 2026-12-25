// SPDX-License-Identifier: MIT
pragma solidity *;

contract Base {
    function f() public virtual {}
}

contract A is Base {
    function f() public virtual override {}
}

contract B is Base {
    function f() public virtual override {}
}

contract C is A, B {}
