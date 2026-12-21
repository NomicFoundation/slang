// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

contract A is I {
    function f() external virtual override {}
}

contract B is I {
    function f() external virtual override {}
}

contract C is A, B {
    function f() external override(A, B) {}
}

// Both override paths from 'C.f' lead to 'I.f'.
contract D is I, C {}
