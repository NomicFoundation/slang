// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

contract A is I {
    function f() external virtual override {}
}

contract B is A {
    function f() external override {}
}

// 'B.f' overrides 'I.f' through 'A.f'.
contract C is I, B {}
