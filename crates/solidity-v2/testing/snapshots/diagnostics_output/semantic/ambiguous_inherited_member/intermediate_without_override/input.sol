// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

contract A is I {
    // Has no 'override', which is an error before 0.8.8. Until then
    // 'C' does not treat it as an override of 'I.f'.
    function f() external virtual {}
}

contract B is A {
    function f() external override {}
}

contract C is I, B {}
