// SPDX-License-Identifier: MIT
pragma solidity *;

interface I {
    function f() external;
}

contract A {
    function f() external virtual {}
}

contract B is A, I {
    function f() external override(A, I) {}
}

// 'B.f' overrides 'I.f', but also 'A.f', which does not lead to 'I.f'.
contract C is I, B {}
